//! What must hold for every valid portfolio, and a second calculation to compare with.

use proptest::prelude::*;
use rust_decimal::{Decimal, RoundingStrategy};
use stromkennzeichnung::Source::*;
use stromkennzeichnung::{Delivery, Label, LabelMix, Mix, MixKind, Origin, Portfolio, Reference, Source};

/// Shares in 1/10,000 % by cutting 100 % at random points; no source is favoured and zeros happen.
fn cut(cuts: &[u32], sources: &[Source], co2: u32) -> Mix {
    let mut points: Vec<u32> = cuts.iter().map(|cut| cut % 1_000_001).collect();
    points.truncate(sources.len() - 1);
    points.extend([0, 1_000_000]);
    points.sort_unstable();
    let shares = points.windows(2).map(|pair| Decimal::new((pair[1] - pair[0]).into(), 4));
    Mix::new(sources.iter().copied().zip(shares), Decimal::new(co2.into(), 4)).unwrap()
}

const GREY: [Source; 4] = [Nuclear, Coal, NaturalGas, OtherFossil];

fn grey() -> impl Strategy<Value = Mix> {
    let cuts = prop::collection::vec(prop_oneof![any::<u32>(), 0..20_000_u32], 3);
    (cuts, 0..100_000_000_u32).prop_map(|(cuts, co2)| cut(&cuts, &GREY, co2))
}

fn unknown() -> impl Strategy<Value = Mix> {
    let sources = [Nuclear, Coal, NaturalGas, OtherFossil, Renewable];
    let mix = (prop::collection::vec(any::<u32>(), 4), 0..100_000_000_u32);
    mix.prop_map(move |(cuts, co2)| cut(&cuts, &sources, co2))
}

fn reference() -> impl Strategy<Value = Reference> {
    (unknown(), grey(), 1..1_000_000_u32).prop_map(|(unknown, grey, eeg)| {
        // The German average: a grey mix, with `eeg` taking its part of coal, which gets the rest.
        let eeg = Decimal::new(eeg.into(), 4);
        let german = [(Coal, Decimal::ONE_HUNDRED - eeg), (Eeg, eeg)];
        Reference::new(2025, "random", Mix::new(german, grey.co2()).unwrap(), unknown).unwrap()
    })
}

/// kWh, the share covered by guarantees in %, and purchases as weights.
fn delivery(most: u64) -> impl Strategy<Value = Delivery> {
    let kwh = prop_oneof![1..5000_u64, 1..most];
    let purchase = (1..1000_u64, prop_oneof![Just(Origin::Unknown), grey().prop_map(Origin::Mix)]);
    let countries = prop::sample::select(vec!["NO", "AT", "DE"]);
    (kwh, 0..=100_u64, countries, prop::collection::vec(purchase, 1..5)).prop_map(
        |(kwh, covered, country, purchases)| {
            let mwh = if covered == 100 { kwh.div_ceil(1000) } else { kwh / 100 * covered / 1000 };
            let mut left = kwh - kwh.min(mwh * 1000);
            let mut delivery = Delivery::new(kwh).guarantees(country, mwh);
            let last = purchases.len() - 1;
            for (i, (weight, origin)) in purchases.into_iter().enumerate() {
                let part = if i == last { left } else { left / 1000 * weight };
                left -= part;
                delivery =
                    if i == last { delivery.remainder(origin) } else { delivery.purchase(part, origin) };
            }
            delivery
        },
    )
}

#[derive(Clone, Debug)]
struct Input {
    rest: Option<Delivery>,
    products: Vec<Delivery>,
    tenant_kwh: u64,
}

fn input() -> impl Strategy<Value = Input> {
    // At most 6 parts of 1.6 × 10¹¹ kWh, below the limit of 10¹².
    const MOST: u64 = 160_000_000_000;
    let tenants = prop_oneof![Just(0), 0..100_000_u64, 0..MOST];
    (prop::option::of(delivery(MOST)), prop::collection::vec(delivery(MOST), 0..5), tenants)
        .prop_filter("something is delivered", |(rest, products, _)| rest.is_some() || !products.is_empty())
        .prop_map(|(rest, products, tenant_kwh)| Input { rest, products, tenant_kwh })
}

fn portfolio(input: &Input) -> Portfolio {
    let mut portfolio = Portfolio::new(2025).tenant_kwh(input.tenant_kwh);
    if let Some(rest) = &input.rest {
        portfolio = portfolio.rest(rest.clone());
    }
    let products = input.products.iter().enumerate();
    products.fold(portfolio, |portfolio, (i, product)| portfolio.product(format!("P{i}"), product.clone()))
}

/// Half up to one decimal, always written with it.
fn commercially(share: Decimal) -> Decimal {
    let mut rounded = share.round_dp_with_strategy(1, RoundingStrategy::MidpointAwayFromZero);
    rounded.rescale(1);
    rounded
}

fn mixes(label: &Label) -> Vec<&LabelMix> {
    let all = [label.total(), label.german()].into_iter().chain(label.unknown());
    all.chain(label.sales()).chain(label.products()).chain(label.remaining()).collect()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(400))]

    #[test]
    fn every_mix_adds_up_and_the_eeg_share_is_the_same((input, reference) in (input(), reference())) {
        let label = portfolio(&input).label(&reference).unwrap();
        let mut all = mixes(&label);
        let half = input.tenant_kwh / 2;
        let from = if input.rest.is_some() { None } else { Some("P0") };
        let supply = input.rest.as_ref().or(input.products.first()).unwrap();
        let most = Portfolio::new(2025).rest(supply.clone()).label(&reference).unwrap().register().delivered_kwh;
        let tenants = label.tenants(from, half, most.min(1 + half)).unwrap();
        prop_assert_eq!(tenants.kind(), MixKind::Tenants);
        all.push(&tenants);

        let german = *label.german().share(Eeg).unwrap();
        for mix in all {
            let shares = mix.shares();
            prop_assert_eq!(shares.iter().map(|share| share.percent).sum::<Decimal>(), Decimal::ONE_HUNDRED);
            for share in shares {
                prop_assert_eq!(share.percent.scale(), 1);
                prop_assert!((share.percent - share.exact).abs() < Decimal::new(1, 1));
                prop_assert!(!share.percent.is_sign_negative());
                prop_assert!(!share.exact.is_zero() || share.percent.is_zero());
            }
            if let Some(eeg) = mix.share(Eeg) {
                prop_assert_eq!(eeg.percent, commercially(eeg.exact));
                if matches!(mix.kind(), MixKind::Product | MixKind::Remaining | MixKind::German) {
                    prop_assert_eq!(*eeg, german);
                }
            }
            if !mix.countries().is_empty() {
                let countries = mix.countries().iter().map(|share| share.percent).sum::<Decimal>();
                prop_assert_eq!(countries, Decimal::ONE_HUNDRED);
            }
        }
    }

    #[test]
    fn the_order_of_products_changes_no_figure((input, reference) in (input(), reference())) {
        let label = portfolio(&input).label(&reference).unwrap();
        let mut turned = input.clone();
        turned.products.reverse();
        let turned = portfolio(&turned).label(&reference).unwrap();
        prop_assert_eq!(label.total(), turned.total());
        prop_assert_eq!(label.remaining(), turned.remaining());
        prop_assert_eq!(label.register(), turned.register());
        for (a, b) in label.products().iter().zip(turned.products().iter().rev()) {
            prop_assert_eq!(a.shares(), b.shares());
        }
    }
}

/// One purchase in every way the crate can be given it: split, and in another order.
#[test]
fn the_order_and_the_splitting_of_purchases_change_nothing() {
    let coal = Mix::of(Coal, Decimal::from(900)).unwrap();
    let gas = Mix::of(NaturalGas, Decimal::from(400)).unwrap();
    let german = Mix::new([(Coal, Decimal::from(49)), (Eeg, Decimal::from(51))], Decimal::from(300)).unwrap();
    let reference = Reference::new(2025, "test", german, coal).unwrap();
    let label = |delivery| Portfolio::new(2025).rest(delivery).label(&reference).unwrap();
    let one = label(
        Delivery::new(10_000).guarantees("NO", 1).purchase(6_000, Origin::Unknown).purchase(3_000, gas),
    );
    let other = label(
        Delivery::new(10_000)
            .purchase(1_000, gas)
            .purchase(4_000, Origin::Unknown)
            .purchase(2_000, gas)
            .purchase(2_000, Origin::Unknown)
            .guarantees("NO", 1),
    );
    assert_eq!(one, other);
}

/// The label calculated a second time, in another way: from fractions reduced at every step.
mod again {
    #[derive(Clone, Copy, Debug)]
    pub struct Fraction(pub u128, pub u128);

    fn gcd(a: u128, b: u128) -> u128 {
        if b == 0 { a } else { gcd(b, a % b) }
    }

    impl Fraction {
        pub fn new(n: u128, d: u128) -> Self {
            let g = gcd(n, d).max(1);
            Self(n / g, d / g)
        }

        pub fn times(self, other: Self) -> Self {
            let (a, b) = (Self::new(self.0, other.1), Self::new(other.0, self.1));
            Self(a.0 * b.0, a.1 * b.1)
        }

        /// Rounded half up at `decimals`, by comparing with the half instead of adding it.
        pub fn rounded(self, decimals: u32) -> u128 {
            let n = self.0 * 10_u128.pow(decimals);
            let (down, rest) = (n / self.1, n % self.1);
            if rest >= self.1 - rest { down + 1 } else { down }
        }
    }
}

/// Purchases of `first` (as unknown origin) and `second` in kWh, and guarantees in MWh.
type Bought = (u64, u64, u64);

fn bought() -> impl Strategy<Value = Bought> {
    let kwh = || prop_oneof![1..10_000_u64, 1..100_000_000_000_u64];
    (kwh(), kwh(), prop_oneof![0..10_u64, 0..100_000_000_u64])
}

fn units(value: Decimal) -> u128 {
    u128::try_from(value.mantissa()).unwrap() * 10_u128.pow(4 - value.scale())
}

/// One mix: Σ of its deliveries, `tenant` kWh on top, and the other sources reduced to `left` millionths.
fn check(
    mix: &LabelMix,
    parts: &[Bought],
    of: [&Mix; 2],
    tenant: u64,
    left: u32,
) -> Result<(), TestCaseError> {
    use again::Fraction;
    let sum = |part: fn(&Bought) -> u64| parts.iter().map(|b| u128::from(part(b))).sum::<u128>();
    let (a, b, green) = (sum(|b| b.0), sum(|b| b.1), sum(|b| b.2) * 1000);
    let kwh = a + b + green + u128::from(tenant);
    let left = Fraction::new(left.into(), 1_000_000);
    let taken = Fraction::new(1_000_000 - left.0 * (1_000_000 / left.1), 1_000_000);

    let grey = |source| a * units(of[0].share(source)) + b * units(of[1].share(source));
    let hundred = 1_000_000;
    let mut expected: Vec<_> = GREY
        .into_iter()
        .map(|source| (source, Fraction::new(grey(source), kwh * 10_000).times(left)))
        .collect();
    let renewable = grey(Renewable) + green * hundred;
    expected.push((Renewable, Fraction::new(renewable, kwh * 10_000).times(left)));
    expected.push((TenantEeg, Fraction::new(u128::from(tenant) * hundred, kwh * 10_000)));
    expected.push((Eeg, Fraction::new((a + b + green) * hundred, kwh * 10_000).times(taken)));
    for (source, part) in expected {
        let Some(share) = mix.share(source) else {
            prop_assert_eq!(part.0, 0, "{:?}", source);
            continue;
        };
        let shown = u128::try_from(commercially(share.exact).mantissa()).unwrap();
        prop_assert_eq!(shown, part.rounded(1), "{:?} in {:?}", source, mix.kind());
    }
    let co2 = Fraction::new(a * units(of[0].co2()) + b * units(of[1].co2()), kwh * 10_000).times(left);
    prop_assert_eq!(mix.co2(), Decimal::from(co2.rounded(0)));
    let waste = Fraction::new(grey(Nuclear), kwh * 1_000_000).times(left).times(Fraction::new(27, 1));
    prop_assert_eq!(mix.waste(), Decimal::new(waste.rounded(0).try_into().unwrap(), 4));
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(400))]

    #[test]
    fn a_second_calculation_agrees(
        (rest, product, tenant) in (bought(), bought(), prop_oneof![Just(0), 1..100_000_000_000_u64]),
        (first, second) in (unknown(), grey()),
        eeg in 1..1_000_000_u32,
    ) {
        let share = Decimal::new(eeg.into(), 4);
        let german = Mix::new([(Coal, Decimal::ONE_HUNDRED - share), (Eeg, share)], Decimal::ZERO).unwrap();
        let reference = Reference::new(2025, "random", german, first).unwrap();
        let delivery = |(a, b, green): Bought| {
            Delivery::new(a + b + green * 1000).guarantees("NO", green).purchase(a, Origin::Unknown).purchase(b, second)
        };
        let portfolio = Portfolio::new(2025).rest(delivery(rest)).product("P", delivery(product)).tenant_kwh(tenant);
        let label = portfolio.label(&reference).unwrap();

        let (of, left) = ([&first, &second], 1_000_000 - eeg);
        check(label.total(), &[rest, product], of, tenant, 1_000_000)?;
        let unknown = label.unknown().unwrap();
        check(unknown, &[(rest.0 + product.0, 0, 0)], of, 0, 1_000_000)?;
        prop_assert_eq!(unknown.kwh(), Some(rest.0 + product.0));
        match label.sales() {
            Some(sales) => check(sales, &[rest, product], of, tenant, left)?,
            None => {
                check(label.product("P").unwrap(), &[product], of, 0, left)?;
                check(label.remaining().unwrap(), &[rest], of, 0, left)?;
            }
        }
        // A building that gets all of the product, or all there is where the product does not differ.
        let supplied = if label.sales().is_some() { vec![rest, product] } else { vec![product] };
        let grid = supplied.iter().map(|b| b.0 + b.1 + b.2 * 1000).sum();
        check(&label.tenants(Some("P"), tenant, grid).unwrap(), &supplied, of, tenant, left)?;
    }
}

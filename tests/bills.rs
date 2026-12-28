//! Which mixes a bill shows, the tenants' mix, the register's figures, and the printed table.

use std::time::Instant;

use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use stromkennzeichnung::MixKind::{self, German, Product, Remaining, Sales, Total, Unknown};
use stromkennzeichnung::Source::*;
use stromkennzeichnung::{Delivery, Label, Mix, Origin, Portfolio, Reference};

fn reference() -> Reference {
    let german = [
        (Coal, dec!(22.3)),
        (NaturalGas, dec!(14.7)),
        (OtherFossil, dec!(1.4)),
        (Renewable, dec!(10.7)),
        (Eeg, dec!(50.9)),
    ];
    let unknown = [
        (Nuclear, dec!(3.7)),
        (Coal, dec!(64.4)),
        (NaturalGas, dec!(27.4)),
        (OtherFossil, dec!(2.7)),
        (Renewable, dec!(1.8)),
    ];
    let german = Mix::new(german, dec!(300)).unwrap();
    Reference::new(2025, "test", german, Mix::new(unknown, dec!(775)).unwrap()).unwrap()
}

fn grey(kwh: u64) -> Delivery {
    Delivery::new(kwh).purchase(kwh, Origin::Unknown)
}

fn green(kwh: u64) -> Delivery {
    Delivery::new(kwh).guarantees("NO", kwh.div_ceil(1000))
}

fn label(portfolio: Portfolio) -> Label {
    portfolio.label(&reference()).unwrap()
}

fn bill(label: &Label, products: &[&str]) -> Vec<(MixKind, Option<String>)> {
    let mixes = label.bill(products).unwrap();
    mixes.iter().map(|mix| (mix.kind(), mix.product().map(str::to_owned))).collect()
}

fn product(name: &str) -> (MixKind, Option<String>) {
    (Product, Some(name.to_owned()))
}

#[test]
fn every_row_of_what_goes_on_which_bill() {
    let one_mix = label(Portfolio::new(2025).rest(grey(60_000_000)));
    assert_eq!(bill(&one_mix, &[]), [(Total, None), (Sales, None), (German, None), (Unknown, None)]);

    let two = label(
        Portfolio::new(2025)
            .rest(grey(60_000_000))
            .product("A", green(1000))
            .product("B", green(500).purchase(0, Origin::Unknown)),
    );
    assert_eq!(bill(&two, &[]), [(Total, None), (Remaining, None), (German, None), (Unknown, None)]);
    assert_eq!(
        bill(&two, &["A"]),
        [(Total, None), product("A"), (Remaining, None), (German, None), (Unknown, None)]
    );
    assert_eq!(
        bill(&two, &["B", "A", "B"]),
        [(Total, None), product("B"), product("A"), (Remaining, None), (German, None), (Unknown, None)]
    );

    let no_rest = label(Portfolio::new(2025).product("A", green(1000)).product("B", grey(1000)));
    assert_eq!(bill(&no_rest, &["B"]), [(Total, None), product("B"), (German, None), (Unknown, None)]);
}

#[test]
fn products_with_equal_shares_are_one() {
    // Guide 4.1.2: a second name does not make a second product. The countries may differ.
    let austrian = Delivery::new(5000).guarantees("AT", 5);
    let label = label(Portfolio::new(2025).product("Öko", green(1000)).product("Öko Plus", austrian));
    assert!(label.products().is_empty() && label.remaining().is_none() && label.product("Öko").is_none());
    assert_eq!(bill(&label, &["Öko Plus"]), [(Total, None), (Sales, None), (German, None)]);
    assert!(label.bill(&["Grau"]).is_err());
    let countries: Vec<_> = label
        .sales()
        .unwrap()
        .countries()
        .iter()
        .map(|c| (c.country.as_str().to_owned(), c.percent))
        .collect();
    assert_eq!(countries, [("AT".to_owned(), dec!(83.3)), ("NO".to_owned(), dec!(16.7))]);
}

#[test]
fn a_tenants_mix() {
    let label =
        label(Portfolio::new(2025).rest(grey(1_000_000)).product("Öko", green(1_000_000)).tenant_kwh(40_000));
    // 40 % from the roof, 60 % from the grid: 0.6 × 50.9 = 30.54 % EEG; 0.6 × 0.491 × 100 = 29.46 % guaranteed.
    let mix = label.tenants(Some("Öko"), 40_000, 60_000).unwrap();
    let exact = |source| mix.share(source).unwrap().exact;
    assert_eq!((exact(TenantEeg), exact(Eeg), exact(Renewable)), (dec!(40), dec!(30.54), dec!(29.46)));
    assert_eq!((mix.kwh(), mix.product(), mix.countries().len()), (Some(100_000), Some("Öko"), 1));
    assert_eq!(mix.name(), "Mieterstrommix");
    assert_eq!(mix.basis(), "§ 42a Abs. 5 EnWG; BDEW-Leitfaden 8.10");
    assert_eq!(mix.co2(), dec!(0));

    // From the rest: 775 × 0.491 × 0.6 = 228.3 g/kWh.
    assert_eq!(label.tenants(None, 40_000, 60_000).unwrap().co2(), dec!(228));
    // Only the roof, which has no guarantees; and only the grid.
    assert!(label.tenants(Some("Öko"), 40_000, 0).unwrap().countries().is_empty());
    assert_eq!(label.tenants(None, 40_000, 0).unwrap().share(TenantEeg).unwrap().percent, dec!(100));
    let grid = label.tenants(None, 0, 60_000).unwrap();
    assert_eq!(grid.shares(), label.remaining().unwrap().shares());

    // In the total mix it counts as delivered: 40,000 of 2,040,000 kWh.
    let tenant = label.total().share(TenantEeg).unwrap();
    assert_eq!((tenant.exact.round_dp(4), tenant.percent), (dec!(1.9608), dec!(2.0)));
    assert!(label.remaining().unwrap().share(TenantEeg).is_none());
}

#[test]
fn products_are_one_if_the_label_shows_the_same_shares() {
    // Both 40 % guaranteed, as far as whole guarantees allow: 400 of 999.9 MWh and 280 of 700.4 MWh.
    let part = |kwh, mwh| Delivery::new(kwh).guarantees("NO", mwh).remainder(Origin::Unknown);
    let same = Portfolio::new(2025).product("A", part(999_900, 400)).product("B", part(700_400, 280));
    assert!(label(same.clone()).sales().is_some());
    // 41 % is another product.
    let label = label(same.product("C", part(1_000_000, 410)));
    assert_eq!((label.sales(), label.products().len()), (None, 3));
}

#[test]
fn a_tenants_mix_without_products() {
    // The same shares, but other plants and countries: a building gets what the company sales mix shows.
    let part = |country: &str, co2| {
        let coal = Mix::of(Coal, co2).unwrap();
        Delivery::new(2000).guarantees(country, 1).remainder(coal)
    };
    let portfolio =
        Portfolio::new(2025).product("A", part("NO", dec!(800))).product("B", part("AT", dec!(1000)));
    let label = label(portfolio.tenant_kwh(5000));
    let sales = label.sales().unwrap();
    assert_eq!(sales.countries().len(), 2);
    for product in [None, Some("A"), Some("B")] {
        let grid = label.tenants(product, 0, 4000).unwrap();
        // 900 g/kWh for half of it, less the EEG share.
        assert_eq!((grid.co2(), grid.countries(), grid.product()), (dec!(221), sales.countries(), product));
        assert!(label.tenants(product, 0, 4001).is_err());
    }
}

#[test]
fn the_remainder_is_what_nothing_else_covers() {
    let coal = Mix::of(Coal, dec!(900)).unwrap();
    let start = || Delivery::new(100_300).guarantees("NO", 40);
    let said = start().purchase(20_000, coal).purchase(40_300, Origin::Unknown);
    let left = start().remainder(Origin::Unknown).purchase(20_000, coal);
    let of = |delivery| label(Portfolio::new(2025).rest(delivery));
    assert_eq!(of(said.clone()), of(left.clone()));
    // Added to another delivery, it stays the remainder of its own.
    let both = |delivery| label(Portfolio::new(2025).rest(delivery).rest(Delivery::new(500).remainder(coal)));
    assert_eq!(both(said), both(left));
    // It may be nothing.
    assert_eq!(of(green(85_100).remainder(Origin::Unknown)), of(green(85_100)));
}

#[test]
fn equal_products_beside_another_keep_their_countries() {
    let austrian = Delivery::new(5000).guarantees("AT", 5);
    let portfolio = Portfolio::new(2025).rest(grey(5000)).product("Öko", green(5000));
    let label = label(portfolio.product("Öko Plus", austrian));
    let mixes = [label.product("Öko").unwrap(), label.product("Öko Plus").unwrap()];
    assert_eq!(mixes[0].shares(), mixes[1].shares());
    assert_eq!(mixes.map(|mix| mix.countries()[0].country.to_string()), ["NO", "AT"]);
}

#[test]
fn the_mix_of_unknown_origin_is_named() {
    let half = Delivery::new(1_000_000).guarantees("NO", 500).purchase(500_000, Origin::Unknown);
    let label = label(Portfolio::new(2025).rest(grey(200_000)).product("Halb", half));
    let mix = label.unknown().unwrap();
    assert_eq!((mix.kind(), mix.kwh(), mix.product()), (Unknown, Some(700_000), None));
    assert_eq!((mix.name(), mix.basis()), ("Strom unbekannter Herkunft", "§ 42 Abs. 4 Satz 3 EnWG"));
    assert_eq!((mix.co2(), mix.waste(), mix.countries().len()), (dec!(775), dec!(0.0001), 0));
    let shares: Vec<_> = mix.shares().iter().map(|share| (share.source, share.percent)).collect();
    let expected = [
        (Nuclear, dec!(3.7)),
        (Coal, dec!(64.4)),
        (NaturalGas, dec!(27.4)),
        (OtherFossil, dec!(2.7)),
        (Renewable, dec!(1.8)),
    ];
    assert_eq!(shares, expected);
    // Customers must be told (Bundestag paper 17/6072, p. 87).
    assert_eq!(label.bill(&["Halb"]).unwrap().last().copied(), label.unknown());
}

#[test]
fn without_unknown_electricity_no_such_mix() {
    let zero = green(1000).purchase(0, Origin::Unknown);
    assert!(label(Portfolio::new(2025).rest(zero)).unknown().is_none());
}

#[test]
fn what_is_said_twice_adds_up() {
    let once = Portfolio::new(2025)
        .rest(Delivery::new(3000).guarantees("NO", 1).guarantees("AT", 1).purchase(1000, Origin::Unknown))
        .tenant_kwh(700);
    let twice = Portfolio::new(2025)
        .rest(Delivery::new(2000).guarantees("NO", 1).purchase(1000, Origin::Unknown))
        .rest(Delivery::new(1000).guarantees("AT", 1))
        .tenant_kwh(300)
        .tenant_kwh(400);
    assert_eq!(label(once), label(twice));
}

#[test]
fn every_share_has_one_decimal() {
    let label =
        label(Portfolio::new(2025).rest(green(1_000_000)).product("A", grey(1000)).tenant_kwh(20_000));
    let tenants = label.tenants(None, 1, 499).unwrap();
    assert_eq!(tenants.share(TenantEeg).unwrap().percent, dec!(0.2));
    let mixes = label.bill(&["A"]).unwrap().into_iter().chain([&tenants]);
    for mix in mixes {
        assert!(mix.shares().iter().all(|share| share.percent.scale() == 1), "{:?}", mix.kind());
        assert!(mix.countries().iter().all(|share| share.percent.scale() == 1), "{:?}", mix.kind());
    }
}

#[test]
fn the_registers_figures() {
    let half = Delivery::new(1_000_000).guarantees("NO", 500).purchase(500_000, Origin::Unknown);
    let label = label(Portfolio::new(2025).rest(half).tenant_kwh(1000));
    let register = label.register();
    // 50 % guaranteed and 0.5 × 1.8 % in the electricity of unknown origin, of 1,001,000 kWh.
    let renewable = label.total().share(Renewable).unwrap();
    assert_eq!((register.renewable_percent, renewable.exact.round_dp(3)), (renewable.percent, dec!(50.849)));
    // Tenant electricity is exempt from the EEG share in the company sales mix too (§ 42a Abs. 5 EnWG): 50.9 % of 1,000,000.
    let eeg = label.sales().unwrap().share(Eeg).unwrap();
    assert_eq!(eeg.exact.round_dp(4), dec!(50.8492));
    // Only the guaranteed kWh, before the EEG share is taken off.
    assert_eq!((register.year, register.delivered_kwh, register.guaranteed_kwh), (2025, 1_001_000, 500_000));
}

#[test]
fn the_table() {
    let label = label(Portfolio::new(2025).rest(grey(600_000)).product("Ökostrom", green(400_000)));
    let table = "\
Stromkennzeichnung 2025

                                    Gesamt  Ökostrom  Verbleibend  Deutschland  Unbekannt
Kernkraft                            2.2 %     0.0 %        1.8 %        0.0 %      3.7 %
Kohle                               38.7 %     0.0 %       31.6 %       22.3 %     64.4 %
Erdgas                              16.4 %     0.0 %       13.5 %       14.7 %     27.4 %
Sonstige fossile Energieträger       1.6 %     0.0 %        1.3 %        1.4 %      2.7 %
Erneuerbare mit Herkunftsnachweis   41.1 %    49.1 %        0.9 %       10.7 %      1.8 %
Erneuerbare, EEG-gefördert               –    50.9 %       50.9 %       50.9 %          –
CO₂ in g/kWh                           465         0          381          300        775
Radioaktiver Abfall in g/kWh        0.0001    0.0000       0.0000       0.0000     0.0001

Herkunftsnachweise Gesamt: NO 100.0 %
Herkunftsnachweise Ökostrom: NO 100.0 %
Strom unbekannter Herkunft: 600000 kWh
Bezugsgrößen: test
";
    assert_eq!(label.to_string(), table);
}

/// Run in a release build: `just speed`.
#[test]
#[ignore = "needs an optimised build"]
fn a_million_bills_in_under_a_second() {
    let label = label(Portfolio::new(2025).rest(grey(600_000)).product("Ökostrom", green(400_000)));
    let start = Instant::now();
    let mut sum = Decimal::ZERO;
    for i in 0..1_000_000 {
        let products: &[&str] = if i % 2 == 0 { &["Ökostrom"] } else { &[] };
        sum += label.bill(products).unwrap()[1].co2();
    }
    assert_eq!(sum, dec!(190500000));
    let took = start.elapsed();
    println!("{took:?}");
    assert!(took.as_secs() < 1, "{took:?}");
}

//! Published examples: BDEW's guide, valid from the balancing year 2025, and a supplier's published label.
//!
//! The guide prints results, never the quantities behind them. Where a test says "reconstructed", its input was
//! chosen to give the published figures.

use rust_decimal::{Decimal, RoundingStrategy};
use rust_decimal_macros::dec;
use stromkennzeichnung::Source::*;
use stromkennzeichnung::{Delivery, LabelMix, Mix, Origin, Portfolio, Reference, Source};

/// A mix in the order nuclear, coal, natural gas, other fossil, renewable.
fn mix(shares: [Decimal; 5], co2: Decimal) -> Mix {
    Mix::new([Nuclear, Coal, NaturalGas, OtherFossil, Renewable].into_iter().zip(shares), co2).unwrap()
}

/// A German average of which the test needs only the EEG share.
fn german(eeg: Decimal) -> Mix {
    Mix::new([(Coal, dec!(100) - eeg), (Eeg, eeg)], dec!(300)).unwrap()
}

/// The unrounded share, commercially rounded, as the guide prints it: its shares are not closed to 100 %.
fn at(mix: &LabelMix, source: Source, decimals: u32) -> Decimal {
    let exact = mix.share(source).unwrap().exact;
    exact.round_dp_with_strategy(decimals, RoundingStrategy::MidpointAwayFromZero)
}

fn five(mix: &LabelMix) -> [Decimal; 5] {
    [Nuclear, Coal, NaturalGas, OtherFossil, Renewable].map(|source| at(mix, source, 1))
}

#[test]
fn page_14_the_eeg_share_reduces_every_source() {
    // The figures are the guide's; which source has which does not matter to the calculation.
    let grey = mix([dec!(3.7), dec!(42.9), dec!(40.6), dec!(3.9), dec!(8.9)], dec!(700));
    let reference = Reference::new(2025, "BDEW guide p. 14", german(dec!(60.4)), grey).unwrap();
    let label = Portfolio::new(2025)
        .product("grau", Delivery::new(1_000_000).purchase(1_000_000, Origin::Unknown))
        .product("grün", Delivery::new(1_000_000).guarantees("NO", 1000))
        .label(&reference)
        .unwrap();

    let grey = label.product("grau").unwrap();
    assert_eq!(five(grey), [dec!(1.5), dec!(17.0), dec!(16.1), dec!(1.5), dec!(3.5)]);
    assert_eq!(at(grey, Eeg, 1), dec!(60.4));
    let green = label.product("grün").unwrap();
    assert_eq!((at(green, Renewable, 1), at(green, Eeg, 1)), (dec!(39.6), dec!(60.4)));
}

#[test]
fn page_93_a_whole_label() {
    // Reconstructed: half of the delivery is the green product.
    let rest = mix([dec!(3.62), dec!(63.28), dec!(26.88), dec!(2.60), dec!(3.62)], dec!(760));
    let german = Mix::new(
        [
            (Nuclear, dec!(1.5)),
            (Coal, dec!(25.5)),
            (NaturalGas, dec!(12.1)),
            (OtherFossil, dec!(1.4)),
            (Renewable, dec!(10.4)),
            (Eeg, dec!(49.1)),
        ],
        dec!(324),
    );
    let reference = Reference::new(2023, "BDEW guide p. 93", german.unwrap(), rest).unwrap();
    let label = Portfolio::new(2023)
        .rest(Delivery::new(500_000_000).purchase(500_000_000, Origin::Unknown))
        .product("Ökostrom", Delivery::new(500_000_000).guarantees("NO", 500_000))
        .label(&reference)
        .unwrap();

    assert_eq!(five(label.total()), [dec!(1.8), dec!(31.6), dec!(13.4), dec!(1.3), dec!(51.8)]);
    assert_eq!((label.total().co2(), label.total().waste()), (dec!(380), dec!(0.0000)));

    let remaining = label.remaining().unwrap();
    assert_eq!(five(remaining), [dec!(1.8), dec!(32.2), dec!(13.7), dec!(1.3), dec!(1.8)]);
    assert_eq!((at(remaining, Eeg, 1), remaining.co2()), (dec!(49.1), dec!(387)));

    let green = label.product("Ökostrom").unwrap();
    assert_eq!((at(green, Renewable, 1), at(green, Eeg, 1)), (dec!(50.9), dec!(49.1)));
    assert_eq!((green.co2(), green.waste()), (dec!(0), dec!(0)));

    assert_eq!(five(label.german()), [dec!(1.5), dec!(25.5), dec!(12.1), dec!(1.4), dec!(10.4)]);
    assert_eq!(label.german().co2(), dec!(324));
    assert!(label.sales().is_none());
}

/// A supplier that delivers `mix` to everybody.
fn uniform(kwh: u64, purchases: &[(u64, Mix)]) -> stromkennzeichnung::Label {
    let reference =
        Reference::new(2025, "test", german(dec!(50)), Mix::of(Coal, dec!(900)).unwrap()).unwrap();
    let delivery =
        purchases.iter().fold(Delivery::new(kwh), |delivery, &(kwh, mix)| delivery.purchase(kwh, mix));
    Portfolio::new(2025).rest(delivery).label(&reference).unwrap()
}

#[test]
fn page_90_radioactive_waste_from_several_purchases() {
    let coal = Mix::of(Coal, dec!(900)).unwrap();
    let nuclear = Mix::of(Nuclear, dec!(0)).unwrap();
    let label = uniform(11_470_000, &[(4_000_000, nuclear), (7_470_000, coal)]);
    assert_eq!(label.total().waste(), dec!(0.0009));
}

#[test]
fn page_92_co2_from_several_purchases() {
    // 310.5 billion g over 495 GWh. The table on p. 91 says 593 g/kWh; p. 92 calculates 627, which is right.
    let coal = Mix::of(Coal, dec!(900)).unwrap();
    let hydro = Mix::of(NaturalGas, dec!(0)).unwrap();
    let label = uniform(495_000_000, &[(345_000_000, coal), (150_000_000, hydro)]);
    assert_eq!(label.total().co2(), dec!(627));
}

#[test]
fn page_40_guarantees_are_rounded_up_to_whole_mwh() {
    let reference =
        Reference::new(2025, "test", german(dec!(50)), Mix::of(Coal, dec!(900)).unwrap()).unwrap();
    let label =
        |mwh| Portfolio::new(2025).rest(Delivery::new(85_100).guarantees("NO", mwh)).label(&reference);
    let register = *label(86).unwrap().register();
    assert_eq!((register.guaranteed_kwh, register.delivered_kwh), (85_100, 85_100));
    assert!(label(85).is_err());
    assert!(label(87).is_err());
}

#[test]
fn page_49_countries_by_guarantees() {
    let reference =
        Reference::new(2025, "test", german(dec!(50)), Mix::of(Coal, dec!(900)).unwrap()).unwrap();
    let label = Portfolio::new(2025)
        .rest(
            Delivery::new(100_000)
                .guarantees("AT", 25)
                .guarantees("NO", 25)
                .purchase(50_000, Origin::Unknown),
        )
        .label(&reference)
        .unwrap();
    let countries: Vec<_> =
        label.total().countries().iter().map(|share| (share.country.to_string(), share.percent)).collect();
    assert_eq!(countries, [("AT".to_owned(), dec!(50)), ("NO".to_owned(), dec!(50))]);
}

#[test]
fn a_published_label_with_tenant_electricity() {
    // Stadtwerke Eckernförde, 2025, tenants' mix: 10.79 % tenant electricity, the rest from the remaining mix of
    // 26.0 % coal, 19.3 % gas, 3.0 % other fossil, 0.9 % renewable, 50.9 % EEG and 347 g/kWh. That mix, before the
    // EEG share, is reconstructed from its rounded figures.
    let before = |share: Decimal| (share / dec!(0.491)).round_dp(2);
    let (gas, other, renewable) = (before(dec!(19.3)), before(dec!(3.0)), before(dec!(0.9)));
    let coal = dec!(100) - gas - other - renewable;
    let rest = mix([dec!(0), coal, gas, other, renewable], (dec!(347) / dec!(0.491)).round_dp(2));
    let reference = Reference::new(2025, "BDEW", german(dec!(50.9)), rest).unwrap();
    let label = Portfolio::new(2025)
        .rest(Delivery::new(10_000_000).purchase(10_000_000, Origin::Unknown))
        .product("Ökostrom", Delivery::new(1_000_000).guarantees("NO", 1000))
        .tenant_kwh(107_900)
        .label(&reference)
        .unwrap();

    let tenants = label.tenants(None, 10_790, 89_210).unwrap();
    assert_eq!(at(&tenants, TenantEeg, 2), dec!(10.79));
    assert_eq!(at(&tenants, Eeg, 2), dec!(45.41));
    assert_eq!(tenants.co2(), dec!(310));
    for (source, published) in
        [(Coal, dec!(23.17)), (NaturalGas, dec!(17.20)), (OtherFossil, dec!(2.64)), (Renewable, dec!(0.78))]
    {
        // Published from inputs with more digits than the label prints; coal also takes the 0.1 by which the printed
        // shares miss 100 %.
        let most = if source == Coal { dec!(0.1) } else { dec!(0.05) };
        assert!((at(&tenants, source, 2) - published).abs() <= most, "{source:?}");
    }
}

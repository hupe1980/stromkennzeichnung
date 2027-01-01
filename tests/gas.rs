//! The label for gas and hydrogen: one test per sentence of § 42d EnWG, and a second calculation.

use proptest::prelude::*;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use stromkennzeichnung::Error;
use stromkennzeichnung::gas::Source::{self, *};
use stromkennzeichnung::gas::{
    self, Delivery, Evidence, Label, LabelMix, Mix, MixKind, Origin, Portfolio, Reference,
};

fn biomethane() -> Mix {
    Mix::of(RenewableGas, dec!(0)).unwrap()
}

fn natural_gas() -> Mix {
    Mix::of(OtherGas, dec!(181.4)).unwrap()
}

fn reference(evidence: Evidence) -> Reference {
    let hydrogen = Mix::of(OtherHydrogen, dec!(300)).unwrap();
    Reference::new(2026, "test", evidence).gas(natural_gas()).hydrogen(hydrogen)
}

fn residual(kwh: u64) -> Delivery {
    Delivery::gas(kwh).remainder(Origin::Residual)
}

fn one(delivery: Delivery) -> Portfolio {
    Portfolio::new(2026).product("Gas", delivery)
}

#[track_caller]
fn label(portfolio: &Portfolio) -> Label {
    portfolio.label(&reference(Evidence::Required)).unwrap()
}

#[track_caller]
fn refused(portfolio: &Portfolio, message: &str) {
    assert_eq!(portfolio.label(&reference(Evidence::Required)).unwrap_err().to_string(), message);
}

fn shares(mix: &LabelMix) -> [Decimal; 6] {
    Source::ALL.map(|source| mix.share(source).percent)
}

/// Abs. 1 Satz 1, Abs. 3 Satz 1: of what this customer got in the billed period.
#[test]
fn a_bill_shows_what_the_customer_got() {
    let tariff = Mix::blend([(dec!(10), biomethane()), (dec!(90), natural_gas())]).unwrap();
    let bill = gas::bill([(12_345, tariff)]).unwrap();
    assert_eq!(shares(&bill), [dec!(10.0), dec!(0), dec!(90.0), dec!(0), dec!(0), dec!(0)]);
    assert_eq!((bill.co2(), bill.kwh()), (dec!(163), 12_345)); // 0.9 × 181.4 = 163.26
    assert_eq!((bill.kind(), bill.basis()), (MixKind::Bill, "§ 42d Abs. 1 Satz 1 EnWG"));

    let changed = gas::bill([(3_000, natural_gas()), (9_000, tariff)]).unwrap();
    assert_eq!(changed.share(RenewableGas).percent, dec!(7.5));
    // 181.4 × 0.925 = 167.795
    assert_eq!(changed.co2(), dec!(168));
}

/// Abs. 1 Satz 2, Abs. 3 Satz 2: of everything delivered in the calendar year, in Germany and in all member states.
#[test]
fn a_supplier_shows_germany_and_all_states() {
    let austria = Delivery::gas(1_000_000).purchase(1_000_000, biomethane());
    let germany = Portfolio::new(2026)
        .product("Erdgas", residual(2_500_000))
        .product("Biogas", Delivery::gas(500_000).guarantees(RenewableGas, 500, dec!(20)));
    let alone = label(&germany);
    assert_eq!(alone.all_states(), None);
    let label = label(&germany.abroad("AT", austria));
    assert_eq!(label.germany(), alone.germany());
    assert_eq!(label.germany().share(RenewableGas).percent, dec!(16.7));
    // (2.5 × 181.4 + 0.5 × 20) / 3 = 154.5
    assert_eq!(label.germany().co2(), dec!(155));
    let all = label.all_states().unwrap();
    assert_eq!((all.share(RenewableGas).percent, all.kwh(), all.co2()), (dec!(37.5), 4_000_000, dec!(116)));
    assert_eq!(label.germany().basis(), "§ 42d Abs. 1 Satz 2 Nr. 1 EnWG");
    assert_eq!(all.basis(), "§ 42d Abs. 1 Satz 2 Nr. 2 EnWG");
}

/// Abs. 1 Satz 3: figures of an exchange or of a supplier outside the EU may be used, and need no guarantees.
#[test]
fn an_exchange_has_its_own_figures() {
    let figures = Mix::new([(RenewableGas, dec!(2)), (OtherGas, dec!(98))], dec!(178)).unwrap();
    let bought = |origin| one(Delivery::gas(1000).remainder(origin));
    assert_eq!(label(&bought(Origin::Exchange(figures))).germany().share(RenewableGas).percent, dec!(2.0));
    refused(
        &bought(Origin::Mix(figures)),
        "product \"Gas\": renewable_gas in a purchase; its share needs cancelled guarantees of origin (§ 42d \
         Abs. 5 EnWG)",
    );
}

/// Abs. 2 Satz 1: six categories, in this order. Satz 4: blended hydrogen apart, with what is renewable and low-carbon.
#[test]
fn blended_hydrogen_is_named_apart() {
    assert_eq!(Source::ALL.map(Source::key)[..3], ["renewable_gas", "low_carbon_gas", "other_gas"]);
    let blend = Delivery::gas(1_000_000)
        .guarantees(RenewableHydrogen, 30, dec!(0))
        .guarantees(LowCarbonHydrogen, 20, dec!(90))
        .hydrogen_limit(dec!(10))
        .remainder(Origin::Residual);
    let pure = Delivery::hydrogen(1_000_000).remainder(Origin::Residual);
    let mixed = label(&Portfolio::new(2026).product("Blend", blend).product("H2", pure));

    let hydrogen = mixed.product("Blend").unwrap().hydrogen().unwrap();
    assert_eq!(
        (hydrogen.percent, hydrogen.renewable_percent, hydrogen.low_carbon_percent),
        (dec!(5.0), dec!(3.0), dec!(2.0))
    );
    // Hydrogen from a network of its own is not blended into anything.
    assert_eq!(mixed.product("H2").unwrap().hydrogen(), None);
    assert_eq!(mixed.germany().hydrogen(), Some(hydrogen));
    assert_eq!(mixed.germany().share(OtherHydrogen).percent, dec!(50.0));

    let tariff = Mix::new([(OtherGas, dec!(95)), (RenewableHydrogen, dec!(5))], dec!(172)).unwrap();
    assert_eq!(gas::bill([(100, tariff)]).unwrap().hydrogen().unwrap().percent, dec!(5.0));
    let alone = Mix::of(RenewableHydrogen, dec!(0)).unwrap();
    assert_eq!(gas::bill([(100, alone)]).unwrap().hydrogen(), None);
}

/// Abs. 5 Satz 1 and 4, Abs. 6: guarantees are needed once there is a register, or another system in its place.
#[test]
fn guarantees_are_needed_once_they_exist() {
    let purchased = one(Delivery::gas(1000).purchase(1000, biomethane()));
    assert!(matches!(purchased.label(&reference(Evidence::Required)), Err(Error::Unproven { .. })));
    let label = purchased.label(&reference(Evidence::NotYet)).unwrap();
    assert_eq!(label.germany().share(RenewableGas).percent, dec!(100.0));
    assert!(label.guaranteed().is_empty());
}

/// Abs. 5 Satz 2: guarantees for hydrogen up to what the gas network may carry.
#[test]
fn hydrogen_in_gas_has_a_limit() {
    let with =
        |mwh| Delivery::gas(100_500).guarantees(RenewableHydrogen, mwh, dec!(0)).remainder(Origin::Residual);
    // 10 % of 100.5 MWh are 10.05 MWh: eleven guarantees, as the last may cover less than its MWh.
    label(&one(with(11).hydrogen_limit(dec!(10))));
    refused(
        &one(with(12).hydrogen_limit(dec!(10))),
        "product \"Gas\": 12 guarantees for hydrogen, but the gas network may carry only 11 MWh (§ 42d Abs. 5 \
         Satz 2 EnWG)",
    );
    refused(
        &one(with(1)),
        "product \"Gas\": guarantees for hydrogen from a gas network; give the share of hydrogen it may carry (§ 42d \
         Abs. 5 Satz 2 EnWG)",
    );
    refused(
        &one(with(1).hydrogen_limit(dec!(101))),
        "product \"Gas\": a network that may carry 101 % hydrogen; it must be from 0 to 100 with at most 4 decimals",
    );
}

/// Abs. 5 Satz 3: no guarantees for gas where hydrogen comes from a network of its own.
#[test]
fn gas_is_no_hydrogen() {
    refused(
        &one(Delivery::hydrogen(1000).guarantees(RenewableGas, 1, dec!(0))),
        "product \"Gas\": renewable_gas in a delivery from a hydrogen network (§ 42d Abs. 5 Satz 3 EnWG)",
    );
    refused(
        &one(Delivery::hydrogen(1000).purchase(1000, natural_gas())),
        "product \"Gas\": other_gas in a delivery from a hydrogen network (§ 42d Abs. 5 Satz 3 EnWG)",
    );
}

/// Abs. 7 Satz 1: what has no proof takes the residual mix, here one with renewables nobody claimed.
#[test]
fn the_residual_mix_fills_the_rest() {
    let published = Mix::new([(RenewableGas, dec!(0.4)), (OtherGas, dec!(99.6))], dec!(180.7)).unwrap();
    let portfolio =
        one(Delivery::gas(100_000).guarantees(RenewableGas, 50, dec!(0)).remainder(Origin::Residual));
    let of = |year| portfolio.label(&Reference::new(year, "UBA", Evidence::Required).gas(published));
    let label = of(2026).unwrap();
    assert_eq!(label.germany().share(RenewableGas).percent, dec!(50.2));
    assert_eq!(label.guaranteed()[0].kwh, 50_000); // not the 0.2 % of the residual mix
    assert!(of(2025).is_ok());
    for year in [2024, 2027] {
        assert_eq!(
            of(year).unwrap_err().to_string(),
            format!(
                "the portfolio is of 2026, the residual mix of {year}; it must be of the same year or the one before"
            )
        );
    }
}

/// Abs. 8: the yearly figures and the quantities behind them come from the same input.
#[test]
fn the_label_holds_what_the_authority_gets() {
    let portfolio = Portfolio::new(2026)
        .product("Erdgas", residual(900_000))
        .product("Biogas", Delivery::gas(99_500).guarantees(RenewableGas, 100, dec!(0)))
        // Another state's guarantees are not in the German register's figures.
        .abroad("AT", Delivery::gas(7000).guarantees(RenewableGas, 7, dec!(0)));
    let label = label(&portfolio);
    let products: u64 = label.products().iter().map(LabelMix::kwh).sum();
    assert_eq!((products, label.germany().kwh()), (999_500, 999_500));
    // The last guarantee covers half its MWh.
    assert_eq!(
        label.guaranteed().iter().map(|g| (g.source, g.kwh)).collect::<Vec<_>>(),
        [(RenewableGas, 99_500)]
    );
}

/// Abs. 1 Satz 2 Nr. 2: all member states but Germany can be abroad.
#[test]
fn every_member_state_is_known() {
    let codes = "AT BE BG CY CZ DK EE ES FI FR GR HR HU IE IT LT LU LV MT NL PL PT RO SE SI SK";
    let all = codes.split(' ').fold(one(residual(1000)), |portfolio, code| {
        portfolio.abroad(code, Delivery::gas(1000).purchase(1000, natural_gas()))
    });
    assert_eq!(label(&all).all_states().unwrap().kwh(), 27_000);
}

#[test]
fn what_does_not_add_up_is_refused() {
    let gas = || Portfolio::new(2026).product("Gas", residual(1000));
    refused(&Portfolio::new(2025), "the portfolio is of 2025; the rules computed here begin with 2026");
    refused(&Portfolio::new(2026), "the portfolio has no deliveries");
    refused(&gas().product("Gas", residual(1)), "product \"Gas\" is there twice");
    refused(&gas().product(" ", residual(1)), "the name \" \" is empty or holds control characters");
    refused(&one(residual(0)), "product \"Gas\": nothing was delivered");
    refused(&gas().product("Rest", residual(1_000_000_000_000)), "more than 1,000,000,000,000 kWh");
    refused(
        &one(Delivery::gas(1500).guarantees(RenewableGas, 1, dec!(0))),
        "product \"Gas\": 1500 kWh delivered, 1000 kWh covered by guarantees and 0 kWh by purchases: 500 kWh \
         without origin",
    );
    refused(
        &one(Delivery::gas(1000).purchase(u64::MAX, natural_gas()).remainder(Origin::Residual)),
        "product \"Gas\": 1000 kWh delivered, 0 kWh covered by guarantees and 18446744073709551615 kWh by purchases: \
         18446744073709550615 kWh too many",
    );
    refused(
        &one(Delivery::gas(1000).guarantees(RenewableGas, u64::MAX, dec!(0)).guarantees(
            LowCarbonGas,
            9,
            dec!(0),
        )),
        "product \"Gas\": 18446744073709551615 guarantees for 1000 kWh, but only 1 can be used",
    );
    refused(
        &one(Delivery::gas(1000).guarantees(RenewableGas, 2, dec!(0))),
        "product \"Gas\": 2 guarantees for 1000 kWh, but only 1 can be used",
    );
    refused(
        &one(residual(1000).remainder(natural_gas())),
        "product \"Gas\": only one purchase can be the remainder; give the kWh of the others",
    );
    refused(
        &one(Delivery::gas(1000).guarantees(OtherGas, 1, dec!(0))),
        "product \"Gas\": guarantees for other_gas; there are only such for renewable and low-carbon sources",
    );
    refused(
        &one(Delivery::gas(1000).guarantees(RenewableGas, 1, dec!(-1))),
        "product \"Gas\": guarantees: CO₂ of -1 g/kWh; it must be from 0 to 10,000 with at most 8 decimals",
    );
    refused(
        &gas().abroad("AT", residual(1000)),
        "deliveries in AT: the residual mix given is the German one; give that of AT as a mix",
    );
    let austria = || Delivery::gas(1000).purchase(1000, natural_gas());
    refused(&gas().abroad("AT", austria()).abroad("AT", austria()), "deliveries in AT are there twice");
    for code in ["CH", "DE", "at", ""] {
        refused(
            &gas().abroad(code, austria()),
            &format!(
                "{code:?} is not the code of another member state of the European Union, such as \"AT\""
            ),
        );
    }
    let bare = Reference::new(2026, "test", Evidence::NotYet);
    assert_eq!(
        gas().label(&bare).unwrap_err().to_string(),
        "product \"Gas\": gas from the residual mix, but the reference figures have none for gas"
    );
    let unnamed = Reference::new(2026, "", Evidence::NotYet).gas(natural_gas());
    assert_eq!(gas().label(&unnamed), Err(Error::Name(String::new())));
}

#[test]
fn mixes_and_bills_that_do_not_add_up() {
    let message = |result: Result<Mix, Error>| result.unwrap_err().to_string();
    assert_eq!(
        message(Mix::new([(OtherGas, dec!(99))], dec!(0))),
        "the shares of a mix add up to 99 %, not 100 %"
    );
    assert_eq!(
        message(Mix::new([(OtherGas, dec!(50)), (OtherGas, dec!(50))], dec!(0))),
        "other_gas is in the mix twice"
    );
    let blend = |a, b| Mix::blend([(a, biomethane()), (b, natural_gas())]);
    assert_eq!(message(blend(dec!(10), dec!(80))), "the shares of a mix add up to 90 %, not 100 %");
    assert_eq!(message(blend(dec!(100), dec!(100))), "the shares of a mix add up to 200 %, not 100 %");
    // 0.0000001 % of 181.4 g has more decimals than a mix may have.
    assert!(matches!(blend(dec!(99.9999999), dec!(0.0000001)), Err(Error::Co2 { decimals: 8, .. })));
    assert!(Mix::blend([(dec!(10), blend(dec!(25), dec!(75)).unwrap()), (dec!(90), natural_gas())]).is_ok());

    for extreme in [Decimal::MAX, Decimal::MIN, dec!(0.000000001)] {
        assert_eq!(Mix::of(OtherGas, extreme), Err(Error::Co2 { co2: extreme, decimals: 8 }));
        assert_eq!(blend(extreme, dec!(1)), Err(Error::Share { share: extreme, decimals: 8 }));
    }
    assert_eq!(gas::bill([]), Err(Error::EmptyBill));
    assert_eq!(gas::bill([(0, natural_gas())]), Err(Error::EmptyBill));
    assert_eq!(gas::bill([(u64::MAX, natural_gas()), (u64::MAX, natural_gas())]), Err(Error::TooMuch));
}

#[test]
fn the_largest_figures_fit() {
    let dirty = Mix::of(OtherGas, dec!(10000)).unwrap();
    let most = one(Delivery::gas(1_000_000_000_000).purchase(1_000_000_000_000, dirty));
    let label = label(&most);
    assert_eq!((label.germany().co2(), label.germany().share(OtherGas).exact), (dec!(10000), dec!(100)));
}

#[test]
fn it_prints_as_a_table() {
    let tariff = Mix::blend([(dec!(10), biomethane()), (dec!(90), natural_gas())]).unwrap();
    assert_eq!(
        gas::bill([(12_000, tariff)]).unwrap().to_string(),
        "Produktspezifischer Energieträgermix (12000 kWh)

Gas aus erneuerbaren Quellen           10.0 %
Kohlenstoffarmes Gas                    0.0 %
Sonstiges Gas (Restmix)                90.0 %
Wasserstoff aus erneuerbaren Quellen    0.0 %
Kohlenstoffarmer Wasserstoff            0.0 %
Sonstiger Wasserstoff (Restmix)         0.0 %
CO₂ in g/kWh                              163
"
    );
}

#[cfg(feature = "serde")]
mod json {
    use super::*;
    use stromkennzeichnung::gas::Case;

    const CASE: &str = include_str!("../examples/gas.json");

    #[test]
    fn a_case_reads_back_as_written() {
        let case: Case = serde_json::from_str(CASE).unwrap();
        let again: Case = serde_json::from_str(&serde_json::to_string(&case).unwrap()).unwrap();
        assert_eq!(again, case);
        let label = serde_json::to_value(case.label().unwrap()).unwrap();
        assert_eq!(label["germany"]["shares"][0]["source"], "renewable_gas");
        assert_eq!(label["germany"]["hydrogen"]["percent"], "0.1"); // 1,000 of 1,000,000 MWh
        assert_eq!(label["all_states"]["kind"], "all_states");
        assert_eq!(label["guaranteed"][0]["kwh"], 10_000_000);
    }

    #[test]
    fn a_blend_is_a_mix() {
        let blend = r#"{"blend": [
            {"percent": 10, "of": {"shares": {"renewable_gas": 100}, "co2": 0}},
            {"percent": 90, "of": {"shares": {"other_gas": 100}, "co2": "181.4"}}
        ]}"#;
        let blend: Mix = serde_json::from_str(blend).unwrap();
        assert_eq!(blend, Mix::new([(RenewableGas, dec!(10)), (OtherGas, dec!(90))], dec!(163.26)).unwrap());
    }

    #[test]
    fn what_is_no_case() {
        for (from, to, message) in [
            (r#""network": "hydrogen","#, "", "missing field `network`"),
            (r#""evidence": "not_yet","#, "", "missing field `evidence`"),
            (r#""evidence": "not_yet""#, r#""evidence": "maybe""#, "unknown variant `maybe`"),
            (r#"{"from": "residual"}"#, r#"{"from": "unknown"}"#, "expected \"residual\", a mix, or"),
            (r#""exchange""#, r#""market""#, "unknown field `market`"),
            (
                r#"{"exchange": {"#,
                r#"{"co2": 1, "exchange": {"#,
                "a mix has either `shares` and `co2`, or `blend`",
            ),
            (r#""Wasserstoff": {"#, r#""Erdgas": {"#, "\"Erdgas\" is there twice"),
        ] {
            assert!(CASE.contains(from), "{from}");
            let error = serde_json::from_str::<Case>(&CASE.replace(from, to)).unwrap_err().to_string();
            assert!(error.contains(message), "{error}");
        }
    }
}

/// One delivery in whole MWh: guarantees of two sources, a purchase, and the residual mix for the rest.
#[derive(Clone, Debug)]
struct Random {
    renewable: u64,
    low_carbon: u64,
    purchased: u64,
    residual: u64,
    missing: u64,
    co2: [u32; 3],
}

fn random() -> impl Strategy<Value = Random> {
    (
        1..50_000_u64,
        0..50_000_u64,
        0..90_000_000_u64,
        0..90_000_000_u64,
        0..1000_u64,
        [0..9999_u32, 0..9999, 0..9999],
    )
        .prop_map(|(renewable, low_carbon, purchased, residual, missing, co2)| {
            // Guarantees cover less than their MWh only if nothing else was delivered.
            let missing = if purchased + residual == 0 { missing } else { 0 };
            Random { renewable, low_carbon, purchased, residual, missing, co2 }
        })
}

impl Random {
    fn co2(&self, i: usize) -> Decimal {
        Decimal::new(self.co2[i].into(), 1)
    }

    fn kwh(&self) -> u64 {
        (self.renewable + self.low_carbon) * 1000 + self.purchased + self.residual - self.missing
    }

    fn delivery(&self) -> Delivery {
        Delivery::gas(self.kwh())
            .guarantees(RenewableGas, self.renewable, self.co2(0))
            .guarantees(LowCarbonGas, self.low_carbon, self.co2(1))
            .purchase(self.purchased, Mix::of(OtherGas, self.co2(2)).unwrap())
            .remainder(Origin::Residual)
    }

    /// kWh of renewable, low-carbon and other gas, and kg × 1000 of CO₂, by decimals.
    fn sums(&self) -> [Decimal; 4] {
        let (mut renewable, mut low_carbon) = (self.renewable * 1000, self.low_carbon * 1000);
        if renewable > low_carbon {
            renewable -= self.missing;
        } else {
            low_carbon -= self.missing;
        }
        let [a, b, c, d] = [renewable, low_carbon, self.purchased, self.residual].map(Decimal::from);
        [a, b, c + d, a * self.co2(0) + b * self.co2(1) + c * self.co2(2) + d * dec!(181.4)]
    }
}

proptest! {
    #[test]
    fn a_second_calculation_agrees(deliveries in proptest::collection::vec(random(), 1..5)) {
        let build = |order: Vec<(usize, &Random)>| {
            order.into_iter().fold(Portfolio::new(2026), |portfolio, (i, random)| {
                portfolio.product(format!("P{i}"), random.delivery())
            })
        };
        let forward = label(&build(deliveries.iter().enumerate().collect()));
        let backward = label(&build(deliveries.iter().enumerate().rev().collect()));
        prop_assert_eq!(forward.germany(), backward.germany());

        let mut sums = [Decimal::ZERO; 4];
        for random in &deliveries {
            for (sum, more) in sums.iter_mut().zip(random.sums()) {
                *sum += more;
            }
        }
        let kwh = Decimal::from(deliveries.iter().map(Random::kwh).sum::<u64>());
        let germany = forward.germany();
        prop_assert_eq!(Decimal::from(germany.kwh()), kwh);
        for (source, sum) in [RenewableGas, LowCarbonGas, OtherGas].into_iter().zip(sums) {
            let share = germany.share(source);
            let expected = sum * dec!(100) / kwh;
            prop_assert!((share.exact - expected).abs() < dec!(0.00000000000000000001));
            prop_assert!((share.percent - expected).abs() < dec!(0.1));
        }
        prop_assert!((germany.co2() - sums[3] / kwh).abs() <= dec!(0.5000000001));
        prop_assert_eq!(shares(germany).iter().sum::<Decimal>(), dec!(100));
    }

    #[test]
    fn a_bill_agrees_with_a_second_calculation(
        parts in proptest::collection::vec((1..1_000_000_u64, 0..=1000_i64), 1..6)
    ) {
        let tariff = |tenths: i64| {
            let green = Decimal::new(tenths, 1);
            Mix::blend([(green, biomethane()), (dec!(100) - green, natural_gas())]).unwrap()
        };
        let bill = gas::bill(parts.iter().map(|&(kwh, tenths)| (kwh, tariff(tenths)))).unwrap();
        let kwh: Decimal = parts.iter().map(|&(kwh, _)| Decimal::from(kwh)).sum();
        let green: Decimal = parts.iter().map(|&(kwh, tenths)| Decimal::from(kwh) * Decimal::new(tenths, 1)).sum();
        prop_assert!((bill.share(RenewableGas).exact - green / kwh).abs() < dec!(0.00000000000000000001));
        let co2 = dec!(1.814) * (dec!(100) - green / kwh);
        prop_assert!((bill.co2() - co2).abs() <= dec!(0.5000000001));
    }
}

//! Every rule that refuses input, with its message; and input at and beyond the limits.

use std::time::Instant;

use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use stromkennzeichnung::Source::*;
use stromkennzeichnung::{Country, Delivery, Error, Mix, Origin, Portfolio, Reference};

const MOST: u64 = 1_000_000_000_000;

fn unknown() -> Mix {
    Mix::new([(Coal, dec!(98.2)), (Renewable, dec!(1.8))], dec!(775)).unwrap()
}

fn german() -> Mix {
    Mix::new([(Coal, dec!(49.1)), (Eeg, dec!(50.9))], dec!(300)).unwrap()
}

fn reference() -> Reference {
    Reference::new(2025, "test", german(), unknown()).unwrap()
}

fn grey(kwh: u64) -> Delivery {
    Delivery::new(kwh).purchase(kwh, Origin::Unknown)
}

#[track_caller]
fn refused(portfolio: Portfolio, message: &str) {
    assert_eq!(portfolio.label(&reference()).unwrap_err().to_string(), message);
}

fn rest(delivery: Delivery) -> Portfolio {
    Portfolio::new(2025).rest(delivery)
}

fn product(delivery: Delivery) -> Portfolio {
    rest(grey(1000)).product("Ökostrom", delivery)
}

#[test]
fn mixes_that_do_not_add_up() {
    let message = |result: Result<Mix, Error>| result.unwrap_err().to_string();
    assert_eq!(
        message(Mix::new([(Coal, dec!(95))], dec!(0))),
        "the shares of a mix add up to 95 %, not 100 %"
    );
    assert_eq!(
        message(Mix::new([(Coal, dec!(60)), (Eeg, dec!(40.0001))], dec!(0))),
        "the shares of a mix add up to 100.0001 %, not 100 %"
    );
    assert_eq!(message(Mix::new([], dec!(0))), "the shares of a mix add up to 0 %, not 100 %");
    assert_eq!(message(Mix::new([(Coal, dec!(50)), (Coal, dec!(50))], dec!(0))), "coal is in the mix twice");
}

#[test]
fn figures_out_of_range() {
    let one = |share| Mix::new([(Coal, share), (NaturalGas, dec!(100) - share)], dec!(0)).unwrap_err();
    assert_eq!(
        one(dec!(-1)).to_string(),
        "a share of -1 %; it must be from 0 to 100 with at most 4 decimals"
    );
    assert_eq!(
        one(dec!(33.33333)).to_string(),
        "a share of 33.33333 %; it must be from 0 to 100 with at most 4 decimals"
    );
    assert_eq!(
        Mix::of(Coal, dec!(10000.1)).unwrap_err().to_string(),
        "CO₂ of 10000.1 g/kWh; it must be from 0 to 10,000 with at most 4 decimals"
    );
    for extreme in [Decimal::MAX, Decimal::MIN, Decimal::new(1, 28)] {
        assert_eq!(Mix::of(Coal, extreme), Err(Error::Co2 { co2: extreme, decimals: 4 }));
        assert_eq!(Mix::new([(Coal, extreme)], dec!(0)), Err(Error::Share { share: extreme, decimals: 4 }));
    }
    // Zeros at the end are not decimals.
    assert!(Mix::new([(Coal, dec!(100.0000000))], dec!(900.00000)).is_ok());
}

#[test]
fn reference_figures() {
    let message = |german, unknown| Reference::new(2025, "test", german, unknown).unwrap_err().to_string();
    assert_eq!(
        message(unknown(), unknown()),
        "the German average must have an EEG-supported share between 0 and 100 %, not 0 %"
    );
    assert_eq!(
        message(Mix::of(Eeg, dec!(0)).unwrap(), unknown()),
        "the German average must have an EEG-supported share between 0 and 100 %, not 100 %"
    );
    assert_eq!(message(german(), german()), "eeg cannot be part of the mix of unknown origin");
    let tenant = Mix::new([(Coal, dec!(99)), (TenantEeg, dec!(1))], dec!(900)).unwrap();
    assert_eq!(message(german(), tenant), "tenant_eeg cannot be part of the mix of unknown origin");
}

#[test]
fn a_year_before_the_rules() {
    let early = Portfolio::new(2022).rest(grey(1000)).label(&reference()).unwrap_err();
    assert_eq!(early.to_string(), "the portfolio is of 2022; the rules computed here begin with 2023");
}

#[test]
fn another_year() {
    let portfolio = Portfolio::new(2024).rest(grey(1000));
    refused(portfolio, "the portfolio is of 2024, the reference figures are of 2025");
}

#[test]
fn deliveries_without_origin() {
    refused(
        rest(Delivery::new(10_000).guarantees("NO", 2).purchase(7_999, Origin::Unknown)),
        "the rest: 10000 kWh delivered, 2000 kWh covered by guarantees and 7999 kWh by purchases: 1 kWh without origin",
    );
    refused(
        product(Delivery::new(10_000).purchase(10_001, Origin::Unknown)),
        "product \"Ökostrom\": 10000 kWh delivered, 0 kWh covered by guarantees and 10001 kWh by purchases: \
         1 kWh too many",
    );
    refused(product(Delivery::new(0)), "product \"Ökostrom\": nothing was delivered");
    refused(Portfolio::new(2025).tenant_kwh(1000), "the portfolio has no deliveries");
}

#[test]
fn two_remainders() {
    let twice = || grey(1000).remainder(Origin::Unknown).remainder(Origin::Unknown);
    let message = "the rest: only one purchase can be the remainder; give the kWh of the others";
    refused(rest(twice()), message);
    refused(rest(twice()).rest(grey(1000)), message);
    // A remainder hides no kWh that are too many.
    let message =
        "the rest: 1000 kWh delivered, 0 kWh covered by guarantees and 1001 kWh by purchases: 1 kWh too many";
    refused(rest(Delivery::new(1000).purchase(1001, Origin::Unknown).remainder(Origin::Unknown)), message);
}

#[test]
fn more_guarantees_than_can_be_used() {
    refused(
        product(Delivery::new(85_100).guarantees("NO", 80).guarantees("AT", 7)),
        "product \"Ökostrom\": 87 guarantees for 85100 kWh, but only 86 can be used",
    );
}

#[test]
fn green_electricity_without_guarantees() {
    let green = Mix::of(Renewable, dec!(0)).unwrap();
    refused(
        product(Delivery::new(1000).purchase(1000, green)),
        "product \"Ökostrom\": a purchased mix has 100 % renewables; without cancelled guarantees of origin at most \
         2 % are possible, the share in electricity of unknown origin (§ 42 Abs. 5 EnWG)",
    );
    // An upstream supplier passes the unknown mix on, in whole percent.
    let passed_on = Mix::new([(Coal, dec!(98)), (Renewable, dec!(2))], dec!(775)).unwrap();
    assert!(rest(Delivery::new(1000).purchase(1000, passed_on)).label(&reference()).is_ok());
    let a_little_more = Mix::new([(Coal, dec!(97.9999)), (Renewable, dec!(2.0001))], dec!(775)).unwrap();
    let refusal = rest(Delivery::new(1000).purchase(1000, a_little_more)).label(&reference());
    assert!(matches!(refusal, Err(Error::Renewables { .. })));
    refused(
        product(Delivery::new(1000).purchase(1000, german())),
        "product \"Ökostrom\": a purchased mix has eeg; give it without: every customer gets the EEG-supported share \
         of the German average (§ 42 Abs. 3a EnWG)",
    );
    let tenant = Mix::of(TenantEeg, dec!(0)).unwrap();
    refused(
        rest(Delivery::new(1000).purchase(1000, tenant)),
        "the rest: a purchased mix has tenant_eeg; tenant electricity belongs to the portfolio, not to a delivery",
    );
}

#[test]
fn names() {
    let named = |name: &str| rest(grey(1000)).product(name, Delivery::new(1000).guarantees("NO", 1));
    refused(named(" "), "the name \" \" is empty or holds control characters");
    refused(named("Öko\u{1b}[31m"), "the name \"Öko\\u{1b}[31m\" is empty or holds control characters");
    refused(named("A").product("A", grey(1000)), "product \"A\" is there twice");
    assert_eq!(Reference::new(2025, "", german(), unknown()), Err(Error::Name(String::new())));

    let guaranteed = |country: &str| product(Delivery::new(1000).guarantees(country, 1));
    refused(
        guaranteed("no"),
        "product \"Ökostrom\": \"no\" is not a country code of two capital letters, such as \"NO\"",
    );
    for wrong in ["", "N", "NOR", "Ö", "N1"] {
        assert_eq!(wrong.parse::<Country>(), Err(Error::Country(wrong.to_owned())));
    }
}

#[test]
fn questions_the_label_cannot_answer() {
    let green = || Delivery::new(1000).guarantees("NO", 1);
    let label = rest(grey(1000)).product("Ökostrom", green()).tenant_kwh(500).label(&reference()).unwrap();
    assert_eq!(label.bill(&["Öko"]).unwrap_err().to_string(), "the label has no product \"Öko\"");
    assert_eq!(label.tenants(Some("Öko"), 1, 1), Err(Error::NoProduct("Öko".to_owned())));
    let message = "a building with 501 kWh of tenant electricity; the portfolio has 500 kWh";
    assert_eq!(label.tenants(None, 501, 1).unwrap_err().to_string(), message);
    assert_eq!(label.tenants(None, 0, 0).unwrap_err().to_string(), "a building without electricity");
    let message = "a building with 1001 kWh from the grid; only 1000 kWh were delivered";
    assert_eq!(label.tenants(None, 1, 1001).unwrap_err().to_string(), message);
    assert_eq!(label.tenants(None, 1, u64::MAX), Err(Error::Grid { rest_kwh: u64::MAX, delivered: 1000 }));
    // Without differing products a building may be supplied from all of them together, but not from the roofs.
    let one = Portfolio::new(2025).product("A", grey(1000)).product("B", grey(1000)).tenant_kwh(9);
    let one = one.label(&reference()).unwrap();
    assert!(one.tenants(Some("A"), 0, 2000).is_ok());
    assert_eq!(one.tenants(None, 0, 2001), Err(Error::Grid { rest_kwh: 2001, delivered: 2000 }));

    let all = Portfolio::new(2025).product("A", green()).product("B", grey(1000)).tenant_kwh(1);
    let message = "every customer has a product: name the one the building is supplied from";
    assert_eq!(all.label(&reference()).unwrap().tenants(None, 1, 1).unwrap_err().to_string(), message);
}

#[test]
fn the_largest_quantities() {
    let precise = Mix::new([(Nuclear, dec!(33.3333)), (Coal, dec!(66.6667))], dec!(9999.9999)).unwrap();
    let most = rest(Delivery::new(MOST - 1).purchase(MOST - 1, precise)).tenant_kwh(1);
    let label = most.label(&reference()).unwrap();
    // 9999.9999 × 0.491 = 4909.99995…, 33.3333 × 0.491 = 16.3666503.
    assert_eq!(label.sales().unwrap().co2(), dec!(4910));
    let nuclear = label.sales().unwrap().share(Nuclear).unwrap().exact;
    assert_eq!(nuclear, dec!(16.36665029998363334970)); // × (1 − 10⁻¹²)
    let tenants = label.tenants(None, 1, MOST - 1).unwrap();
    assert_eq!(tenants.co2(), dec!(4910));
    assert_eq!(tenants.share(Nuclear).unwrap().exact, dec!(16.36665029998363334970));

    refused(rest(grey(MOST + 1)), "more than 1,000,000,000,000 kWh");
    refused(rest(grey(1000)).tenant_kwh(MOST), "more than 1,000,000,000,000 kWh");
}

#[test]
fn quantities_near_the_limit_of_the_number_type() {
    for kwh in [u64::MAX, u64::MAX - 1, u64::MAX / 2 + 1, u64::MAX / 1000] {
        refused(rest(grey(kwh)).product("A", grey(kwh)).tenant_kwh(kwh), "more than 1,000,000,000,000 kWh");
        let guarantees = rest(Delivery::new(1000).guarantees("NO", kwh).guarantees("AT", kwh));
        assert!(matches!(guarantees.label(&reference()), Err(Error::Guarantees { .. })));
        let two = Delivery::new(1000).purchase(kwh, Origin::Unknown).purchase(kwh, Origin::Unknown);
        assert!(matches!(rest(two).label(&reference()), Err(Error::Origins { .. })));
    }
}

#[test]
fn ten_thousand_products() {
    let mut portfolio = rest(grey(1_000_000));
    for i in 0..10_000 {
        portfolio = portfolio.product(
            format!("Produkt {i}"),
            Delivery::new(1000 + i).guarantees("NO", 1).purchase(i, Origin::Unknown),
        );
    }
    let start = Instant::now();
    let label = portfolio.label(&reference()).unwrap();
    assert_eq!(label.products().len(), 10_000);
    assert_eq!(label.product("Produkt 9999").unwrap().kwh(), Some(10_999));
    // Unoptimised, on a slow machine: quadratic work would take minutes.
    assert!(start.elapsed().as_secs() < 5, "{:?}", start.elapsed());
}

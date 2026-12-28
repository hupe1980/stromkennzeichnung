//! The JSON form of input and label.
#![cfg(feature = "serde")]

use rust_decimal_macros::dec;
use serde_json::{Value, json};
use stromkennzeichnung::{Case, Source};

const CASE: &str = include_str!("../examples/case.json");

fn example() -> Value {
    serde_json::from_str(CASE).unwrap()
}

#[track_caller]
fn refused(case: &str, message: &str) {
    let error = serde_json::from_str::<Case>(case).unwrap_err().to_string();
    assert!(error.starts_with(message), "{error}");
}

/// The example with one text replaced.
#[track_caller]
fn with(from: &str, to: &str) -> String {
    assert_eq!(CASE.matches(from).count(), 1, "{from}");
    CASE.replacen(from, to, 1)
}

#[test]
fn a_case_comes_back_as_it_was() {
    let case: Case = serde_json::from_str(CASE).unwrap();
    let text = serde_json::to_string(&case).unwrap();
    assert_eq!(serde_json::from_str::<Case>(&text).unwrap(), case);
    assert_eq!(case.portfolio.label(&case.reference), case.label());
}

#[test]
fn a_purchase_without_kwh_is_the_remainder() {
    let said = with("{\"from\": \"unknown\"}", "{\"kwh\": 40000000, \"from\": \"unknown\"}");
    let case: Case = serde_json::from_str(CASE).unwrap();
    assert_eq!(case.label(), serde_json::from_str::<Case>(&said).unwrap().label());
    let again = serde_json::to_string(&case).unwrap();
    assert!(again.contains("{\"from\":\"unknown\"}"));
    assert_eq!(serde_json::from_str::<Case>(&again).unwrap(), case);
}

#[test]
fn figures_are_numbers_or_text() {
    let numbers: Case = serde_json::from_str(CASE).unwrap();
    let text: Case = serde_json::from_str(&with("\"coal\": 22.3", "\"coal\": \"22.30\"")).unwrap();
    assert_eq!(numbers, text);
}

#[test]
fn numbers_are_read_digit_by_digit() {
    let read =
        |number: &str| serde_json::from_str::<Case>(&with("\"coal\": 22.3", &format!("\"coal\": {number}")));
    let expected: Case = serde_json::from_str(CASE).unwrap();
    // The last one is what serde_json hands over if any crate switches on its feature `arbitrary_precision`.
    for same in ["22.30", "2.23e1", "\"2.23E1\"", "{\"$serde_json::private::Number\": \"22.3\"}"] {
        assert_eq!(read(same).unwrap(), expected, "{same}");
    }
    for refused in ["\"22.30000000000000000000000000001\"", "1e-40", "1e300", "\"\"", "{}", "null"] {
        let error = read(refused).unwrap_err().to_string();
        assert!(error.contains("expected a number with at most four decimals"), "{refused}: {error}");
    }
}

#[test]
fn what_is_left_out_is_empty() {
    let mut case = example();
    case["portfolio"] = json!({"year": 2025, "products": {"A": {"kwh": 1000, "guarantees": {"NO": 1}}}});
    let label = serde_json::from_value::<Case>(case).unwrap().label().unwrap();
    assert!(label.sales().is_some());
}

#[test]
fn unknown_missing_and_doubled_fields_are_refused() {
    refused(&with("\"guarantees\"", "\"guarantee\""), "unknown field `guarantee`");
    refused(&with("\"tenant_kwh\"", "\"tenants\""), "unknown field `tenants`");
    refused(&with("\"co2\": 560", "\"CO2\": 560"), "unknown field `CO2`");
    refused(&with(", \"co2\": 560", ""), "missing field `co2`");
    refused(&with("\"kwh\": 60000000,", ""), "missing field `kwh`");
    refused(&with("{\"kwh\": 20000000, ", "{\"KWH\": 20000000, "), "unknown field `KWH`");
    refused(
        &with("{\"NO\": 30000, \"AT\": 10000}", "{\"NO\": 30000, \"NO\": 10000}"),
        "\"NO\" is there twice",
    );
    refused(
        &with("\"tenant_kwh\": 120000", "\"tenant_kwh\": 1, \"tenant_kwh\": 2"),
        "duplicate field `tenant_kwh`",
    );
    refused(
        &with("{\"coal\": 35, \"natural_gas\": 65}", "{\"coal\": 35, \"coal\": 65}"),
        "\"coal\" is there twice",
    );
    refused(&with("\"coal\": 35", "\"Kohle\": 35"), "unknown variant `Kohle`");
    let two = with("\"products\": {", "\"products\": {\"Ökostrom\": {\"kwh\": 1},");
    refused(&two, "\"Ökostrom\" is there twice");
}

#[test]
fn values_that_make_no_sense_are_refused_when_read() {
    refused(&with("\"coal\": 35", "\"coal\": 34"), "the shares of a mix add up to 99 %, not 100 %");
    refused(
        &with("\"from\": \"unknown\"", "\"from\": \"unbekannt\""),
        "invalid value: string \"unbekannt\", expected \"unknown\" or a mix",
    );
    refused(&with("\"kwh\": 39999100", "\"kwh\": 39999100.5"), "invalid type: floating point");
    refused(&with("\"kwh\": 39999100", "\"kwh\": -1"), "invalid value: integer `-1`");
    refused(
        &with("\"eeg\": 50.9", "\"tenant_eeg\": 50.9"),
        "the German average must have an EEG-supported share",
    );
}

#[test]
fn a_label_as_json() {
    let label = serde_json::from_str::<Case>(CASE).unwrap().label().unwrap();
    let json = serde_json::to_value(&label).unwrap();
    assert_eq!((&json["year"], &json["sales"]), (&json!(2025), &Value::Null));
    let green = &json["products"][0];
    assert_eq!((&green["kind"], &green["name"]), (&json!("product"), &json!("Ökostrom")));
    assert_eq!(
        (&green["kwh"], &green["co2"], &green["waste"]),
        (&json!(39_999_100), &json!("0"), &json!("0.0000"))
    );
    let eeg = json!({"source": "eeg", "percent": "50.9", "exact": "50.9"});
    assert_eq!(green["shares"].as_array().unwrap().last().unwrap(), &eeg);
    assert_eq!(green["countries"][0], json!({"country": "AT", "percent": "25.0"}));
    assert_eq!(json["register"]["guaranteed_kwh"], json!(39_999_100));
    assert_eq!((&json["unknown"]["kind"], &json["unknown"]["kwh"]), (&json!("unknown"), &json!(40_000_000)));
    assert_eq!(json["register"]["renewable_percent"], json!(label.register().renewable_percent.to_string()));
    let eeg = label.remaining().unwrap().share(Source::Eeg).unwrap();
    assert_eq!(eeg.percent, dec!(50.9));
}

#[test]
fn a_source_has_the_same_name_everywhere() {
    for source in Source::ALL {
        assert_eq!(serde_json::to_value(source).unwrap(), json!(source.key()));
    }
}

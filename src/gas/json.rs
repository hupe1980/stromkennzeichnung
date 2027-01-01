//! The JSON form of the label for gas and hydrogen.

use std::fmt;

use serde::de::{Deserializer, Error as _, MapAccess, Unexpected, Visitor};
use serde::ser::{SerializeStruct, Serializer};
use serde::{Deserialize, Serialize};

use super::{
    Delivery, Evidence, Guarantees, Label, LabelMix, Mix, Network, Origin, Portfolio, Reference, Source,
};
use crate::Error;
use crate::json::{AsMap, Key, Number, Pairs};

/// A portfolio with its reference figures: a supplier's whole label as one JSON file.
///
/// ```
/// use stromkennzeichnung::gas::Case;
///
/// let case: Case = serde_json::from_str(r#"{
///     "reference": {
///         "year": 2026,
///         "source": "example",
///         "evidence": "required",
///         "gas": {"shares": {"other_gas": 100}, "co2": 181.4}
///     },
///     "portfolio": {
///         "year": 2026,
///         "products": {
///             "Biogas 10": {
///                 "network": "gas",
///                 "kwh": 100000,
///                 "guarantees": [{"source": "renewable_gas", "mwh": 10, "co2": 0}],
///                 "purchases": [{"from": "residual"}]
///             }
///         }
///     }
/// }"#)?;
/// assert_eq!(case.label()?.guaranteed()[0].kwh, 10_000);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Case {
    /// The residual mix, and whether guarantees are needed.
    pub reference: Reference,
    /// What the supplier delivered.
    pub portfolio: Portfolio,
}

impl Case {
    /// The label: [`Portfolio::label`].
    ///
    /// # Errors
    ///
    /// Whatever does not add up, by name and amount.
    pub fn label(&self) -> Result<Label, Error> {
        self.portfolio.label(&self.reference)
    }
}

impl Key for Source {
    fn text(&self) -> &str {
        self.key()
    }
}

/// A part of a blend: `{"percent": 10, "of": {…}}`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Part {
    percent: Number,
    of: Mix,
}

/// A mix, or what stands in its place.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawMix {
    shares: Option<Pairs<Source, Number>>,
    co2: Option<Number>,
    blend: Option<Vec<Part>>,
    exchange: Option<Mix>,
}

impl RawMix {
    fn mix<E: serde::de::Error>(self) -> Result<Mix, E> {
        match self {
            Self { shares: Some(shares), co2: Some(co2), blend: None, exchange: None } => {
                Mix::new(shares.0.into_iter().map(|(source, share)| (source, share.0)), co2.0)
                    .map_err(E::custom)
            }
            Self { shares: None, co2: None, blend: Some(parts), exchange: None } => {
                Mix::blend(parts.into_iter().map(|part| (part.percent.0, part.of))).map_err(E::custom)
            }
            _ => Err(E::custom("a mix has either `shares` and `co2`, or `blend`")),
        }
    }
}

impl<'de> Deserialize<'de> for Mix {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        RawMix::deserialize(deserializer)?.mix()
    }
}

impl Serialize for Mix {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let shares: Vec<_> = self.sources().map(|source| (source, self.share(source))).collect();
        let mut out = serializer.serialize_struct("Mix", 2)?;
        out.serialize_field("shares", &AsMap(&shares))?;
        out.serialize_field("co2", &self.co2())?;
        out.end()
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawReference {
    year: u16,
    source: String,
    evidence: Evidence,
    #[serde(default)]
    gas: Option<Mix>,
    #[serde(default)]
    hydrogen: Option<Mix>,
}

impl<'de> Deserialize<'de> for Reference {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let RawReference { year, source, evidence, gas, hydrogen } = RawReference::deserialize(deserializer)?;
        crate::mix::check_name(&source).map_err(D::Error::custom)?;
        Ok(Self { year, source, evidence, gas, hydrogen })
    }
}

impl<'de> Deserialize<'de> for Origin {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Read;
        impl<'de> Visitor<'de> for Read {
            type Value = Origin;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("\"residual\", a mix, or {\"exchange\": a mix}")
            }

            fn visit_str<E: serde::de::Error>(self, text: &str) -> Result<Origin, E> {
                match text {
                    "residual" => Ok(Origin::Residual),
                    _ => Err(E::invalid_value(Unexpected::Str(text), &self)),
                }
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Origin, A::Error> {
                match RawMix::deserialize(serde::de::value::MapAccessDeserializer::new(map))? {
                    RawMix { shares: None, co2: None, blend: None, exchange: Some(mix) } => {
                        Ok(Origin::Exchange(mix))
                    }
                    raw => raw.mix().map(Origin::Mix),
                }
            }
        }
        deserializer.deserialize_any(Read)
    }
}

impl Serialize for Origin {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Residual => serializer.serialize_str("residual"),
            Self::Mix(mix) => mix.serialize(serializer),
            Self::Exchange(mix) => serializer.collect_map([("exchange", mix)]),
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Purchase {
    /// Left out: the kWh nothing else covers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    kwh: Option<u64>,
    from: Origin,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawGuarantees {
    source: Source,
    mwh: u64,
    co2: Number,
}

impl Serialize for Guarantees {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut out = serializer.serialize_struct("Guarantees", 3)?;
        out.serialize_field("source", &self.source)?;
        out.serialize_field("mwh", &self.mwh)?;
        out.serialize_field("co2", &self.co2)?;
        out.end()
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawDelivery {
    network: Network,
    kwh: u64,
    #[serde(default)]
    guarantees: Vec<RawGuarantees>,
    #[serde(default)]
    hydrogen_limit: Option<Number>,
    #[serde(default)]
    purchases: Vec<Purchase>,
}

impl<'de> Deserialize<'de> for Delivery {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = RawDelivery::deserialize(deserializer)?;
        let mut delivery = Self::new(raw.network, raw.kwh);
        delivery.hydrogen_limit = raw.hydrogen_limit.map(|limit| limit.0);
        delivery.purchases =
            raw.purchases.into_iter().map(|purchase| (purchase.kwh, purchase.from)).collect();
        let guarantees = raw.guarantees.into_iter();
        Ok(guarantees.fold(delivery, |delivery, g| delivery.guarantees(g.source, g.mwh, g.co2.0)))
    }
}

impl Serialize for Delivery {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let purchases: Vec<_> = self.purchases.iter().map(|&(kwh, from)| Purchase { kwh, from }).collect();
        let mut out = serializer.serialize_struct("Delivery", 5)?;
        out.serialize_field("network", &self.network)?;
        out.serialize_field("kwh", &self.kwh)?;
        out.serialize_field("guarantees", &self.guarantees)?;
        out.serialize_field("hydrogen_limit", &self.hydrogen_limit)?;
        out.serialize_field("purchases", &purchases)?;
        out.end()
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPortfolio {
    year: u16,
    products: Pairs<String, Delivery>,
    #[serde(default)]
    abroad: Pairs<String, Delivery>,
}

impl<'de> Deserialize<'de> for Portfolio {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = RawPortfolio::deserialize(deserializer)?;
        Ok(Self { year: raw.year, products: raw.products.0, abroad: raw.abroad.0 })
    }
}

impl Serialize for Portfolio {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut out = serializer.serialize_struct("Portfolio", 3)?;
        out.serialize_field("year", &self.year)?;
        out.serialize_field("products", &AsMap(&self.products))?;
        out.serialize_field("abroad", &AsMap(&self.abroad))?;
        out.end()
    }
}

impl Serialize for LabelMix {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut out = serializer.serialize_struct("LabelMix", 7)?;
        out.serialize_field("kind", &self.kind)?;
        out.serialize_field("name", self.name())?;
        out.serialize_field("kwh", &self.kwh)?;
        out.serialize_field("shares", &self.shares)?;
        out.serialize_field("co2", &self.co2)?;
        out.serialize_field("hydrogen", &self.hydrogen)?;
        out.serialize_field("basis", self.basis())?;
        out.end()
    }
}

impl Serialize for Label {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut out = serializer.serialize_struct("Label", 6)?;
        out.serialize_field("year", &self.year)?;
        out.serialize_field("source", &self.source)?;
        out.serialize_field("germany", &self.germany)?;
        out.serialize_field("all_states", &self.all_states)?;
        out.serialize_field("products", &self.products)?;
        out.serialize_field("guaranteed", &self.guaranteed)?;
        out.end()
    }
}

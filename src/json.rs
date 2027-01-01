//! The JSON form of the input: maps for shares, guarantees and products, unknown and doubled keys refused.

use std::fmt;
use std::marker::PhantomData;

use rust_decimal::Decimal;
use serde::de::{Deserializer, Error as _, MapAccess, Unexpected, Visitor};
use serde::ser::{SerializeMap, SerializeStruct, Serializer};
use serde::{Deserialize, Serialize};

use crate::{Country, Delivery, Error, Label, Mix, Origin, Portfolio, Reference, Source};

/// A portfolio with its reference figures: a whole label as one JSON file.
///
/// ```
/// use stromkennzeichnung::Case;
///
/// let case: Case = serde_json::from_str(r#"{
///     "reference": {
///         "year": 2025,
///         "source": "example",
///         "german": {"shares": {"coal": 49.1, "eeg": 50.9}, "co2": 300},
///         "unknown": {"shares": {"coal": 98.2, "renewable": 1.8}, "co2": 775}
///     },
///     "portfolio": {
///         "year": 2025,
///         "products": {"Ökostrom": {"kwh": 85100, "guarantees": {"NO": 86}}},
///         "rest": {"kwh": 100000, "purchases": [{"from": "unknown"}]}
///     }
/// }"#)?;
/// let label = case.label()?;
/// assert_eq!(label.register().guaranteed_kwh, 85_100);
/// println!("{}", serde_json::to_string_pretty(&label)?);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Case {
    /// The year's published figures.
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

pub(crate) trait Key: Ord + Clone {
    fn text(&self) -> &str;
}

impl Key for String {
    fn text(&self) -> &str {
        self
    }
}

impl Key for Source {
    fn text(&self) -> &str {
        self.key()
    }
}

/// A map as pairs in the order written; a doubled key is an error, not overwritten.
pub(crate) struct Pairs<K, V>(pub Vec<(K, V)>);

impl<K, V> Default for Pairs<K, V> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<'de, K: Deserialize<'de> + Key, V: Deserialize<'de>> Deserialize<'de> for Pairs<K, V> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Read<K, V>(PhantomData<(K, V)>);
        impl<'de, K: Deserialize<'de> + Key, V: Deserialize<'de>> Visitor<'de> for Read<K, V> {
            type Value = Pairs<K, V>;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a map")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut seen = std::collections::BTreeSet::new();
                let mut pairs = Vec::new();
                while let Some(key) = map.next_key::<K>()? {
                    if !seen.insert(key.clone()) {
                        return Err(A::Error::custom(format_args!("{:?} is there twice", key.text())));
                    }
                    pairs.push((key, map.next_value()?));
                }
                Ok(Pairs(pairs))
            }
        }
        deserializer.deserialize_map(Read(PhantomData))
    }
}

pub(crate) struct AsMap<'a, K, V>(pub &'a [(K, V)]);

impl<K: Serialize, V: Serialize> Serialize for AsMap<'_, K, V> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.0.iter().map(|(key, value)| (key, value)))
    }
}

impl Serialize for Country {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawMix {
    shares: Pairs<Source, Number>,
    co2: Number,
}

/// A decimal from a number or text, digit by digit.
///
/// `Decimal` reads numbers only if its features match those that other crates switch on in `serde_json`, and rounds
/// what has too many digits.
pub(crate) struct Number(pub Decimal);

/// The key under which `serde_json` passes a number on with its feature `arbitrary_precision`.
const JSON_NUMBER: &str = "$serde_json::private::Number";

impl<'de> Deserialize<'de> for Number {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Read;
        impl<'de> Visitor<'de> for Read {
            type Value = Number;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a decimal number")
            }

            fn visit_str<E: serde::de::Error>(self, text: &str) -> Result<Number, E> {
                let digits = text.split(['e', 'E']).next().unwrap_or_default();
                let number = Decimal::from_str_exact(digits).and_then(|number| {
                    if digits == text { Ok(number) } else { Decimal::from_scientific(text) }
                });
                number.map(Number).map_err(|_| E::invalid_value(Unexpected::Str(text), &self))
            }

            fn visit_u64<E: serde::de::Error>(self, number: u64) -> Result<Number, E> {
                Ok(Number(number.into()))
            }

            fn visit_i64<E: serde::de::Error>(self, number: i64) -> Result<Number, E> {
                Ok(Number(number.into()))
            }

            fn visit_f64<E: serde::de::Error>(self, number: f64) -> Result<Number, E> {
                // The shortest text that reads back as the same number is what was written.
                let text = Decimal::from_str_exact(&number.to_string());
                text.map(Number).map_err(|_| E::invalid_value(Unexpected::Float(number), &self))
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Number, A::Error> {
                match map.next_entry::<String, String>()? {
                    Some((key, text)) if key == JSON_NUMBER => self.visit_str(&text),
                    _ => Err(A::Error::invalid_type(Unexpected::Map, &self)),
                }
            }
        }
        deserializer.deserialize_any(Read)
    }
}

impl<'de> Deserialize<'de> for Mix {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = RawMix::deserialize(deserializer)?;
        Self::new(raw.shares.0.into_iter().map(|(source, share)| (source, share.0)), raw.co2.0)
            .map_err(D::Error::custom)
    }
}

impl Serialize for Mix {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let shares = Source::ALL.map(|source| (source, self.share(source)));
        let shares: Vec<_> = shares.into_iter().filter(|(_, share)| !share.is_zero()).collect();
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
    german: Mix,
    unknown: Mix,
}

impl<'de> Deserialize<'de> for Reference {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = RawReference::deserialize(deserializer)?;
        Self::new(raw.year, raw.source, raw.german, raw.unknown).map_err(D::Error::custom)
    }
}

impl<'de> Deserialize<'de> for Origin {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Read;
        impl<'de> Visitor<'de> for Read {
            type Value = Origin;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("\"unknown\" or a mix")
            }

            fn visit_str<E: serde::de::Error>(self, text: &str) -> Result<Origin, E> {
                match text {
                    "unknown" => Ok(Origin::Unknown),
                    _ => Err(E::invalid_value(Unexpected::Str(text), &self)),
                }
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Origin, A::Error> {
                Mix::deserialize(serde::de::value::MapAccessDeserializer::new(map)).map(Origin::Mix)
            }
        }
        deserializer.deserialize_any(Read)
    }
}

impl Serialize for Origin {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Unknown => serializer.serialize_str("unknown"),
            Self::Mix(mix) => mix.serialize(serializer),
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
struct RawDelivery {
    kwh: u64,
    #[serde(default)]
    guarantees: Pairs<String, u64>,
    #[serde(default)]
    purchases: Vec<Purchase>,
}

impl<'de> Deserialize<'de> for Delivery {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = RawDelivery::deserialize(deserializer)?;
        let purchases = raw.purchases.into_iter().map(|purchase| (purchase.kwh, purchase.from)).collect();
        Ok(Self { kwh: raw.kwh, guarantees: raw.guarantees.0, purchases })
    }
}

impl Serialize for Delivery {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let purchases: Vec<_> = self.purchases.iter().map(|&(kwh, from)| Purchase { kwh, from }).collect();
        let mut out = serializer.serialize_struct("Delivery", 3)?;
        out.serialize_field("kwh", &self.kwh)?;
        out.serialize_field("guarantees", &AsMap(&self.guarantees))?;
        out.serialize_field("purchases", &purchases)?;
        out.end()
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPortfolio {
    year: u16,
    #[serde(default)]
    rest: Option<Delivery>,
    #[serde(default)]
    products: Pairs<String, Delivery>,
    #[serde(default)]
    tenant_kwh: u64,
}

impl<'de> Deserialize<'de> for Portfolio {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = RawPortfolio::deserialize(deserializer)?;
        Ok(Self { year: raw.year, rest: raw.rest, products: raw.products.0, tenant_kwh: raw.tenant_kwh })
    }
}

impl Serialize for Portfolio {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut out = serializer.serialize_map(None)?;
        out.serialize_entry("year", &self.year)?;
        out.serialize_entry("rest", &self.rest)?;
        out.serialize_entry("products", &AsMap(&self.products))?;
        out.serialize_entry("tenant_kwh", &self.tenant_kwh)?;
        out.end()
    }
}

use std::fmt;

use rust_decimal::Decimal;

use crate::Country;

/// The delivery an [`Error`] is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    /// What customers without a product of its own mix got.
    Rest,
    /// A product, by name.
    Product(String),
    /// Deliveries of gas or hydrogen in another member state.
    State(Country),
}

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Rest => f.write_str("the rest"),
            Self::Product(name) => write!(f, "product {name:?}"),
            Self::State(country) => write!(f, "deliveries in {country}"),
        }
    }
}

/// Why there is no label. The message names the delivery, the figure and the amount.
///
/// Sources are given by their name in JSON, such as `coal` or `renewable_gas`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The shares of a mix do not add up to 100 %.
    Sum(Decimal),
    /// A share is negative, above 100 %, or has too many decimals.
    Share {
        /// The share in %.
        share: Decimal,
        /// The most decimals it may have.
        decimals: u32,
    },
    /// CO₂ is negative, above 10,000 g/kWh, or has too many decimals.
    Co2 {
        /// The figure in g/kWh.
        co2: Decimal,
        /// The most decimals it may have.
        decimals: u32,
    },
    /// A mix names a source twice.
    SourceTwice(&'static str),
    /// EEG-supported or tenant electricity in the mix of unknown origin.
    Unknown(&'static str),
    /// EEG-supported or tenant electricity in a purchased mix.
    Purchase {
        /// The delivery.
        delivery: Place,
        /// The source.
        source: &'static str,
    },
    /// The German average has no EEG-supported share, or nothing else.
    EegShare(Decimal),
    /// Not the two capital letters of ISO 3166-1.
    Country(String),
    /// Guarantees from something that is not such a code.
    GuaranteeCountry {
        /// The delivery.
        delivery: Place,
        /// What was given.
        code: String,
    },
    /// A product name, or the source of the reference figures, is empty or holds control characters.
    Name(String),
    /// Two products have the same name.
    ProductTwice(String),
    /// Portfolio and reference figures belong to different years.
    Year {
        /// The portfolio's year.
        portfolio: u16,
        /// The reference figures' year.
        reference: u16,
    },
    /// The year is before the rules this crate computes by.
    TooEarly {
        /// The portfolio's year.
        year: u16,
        /// The first year possible.
        first: u16,
    },
    /// No deliveries.
    Empty,
    /// Nothing was delivered: 0 kWh.
    NothingDelivered {
        /// The delivery.
        delivery: Place,
    },
    /// Guarantees and purchases do not add up to the delivered kWh.
    Origins {
        /// The delivery.
        delivery: Place,
        /// Delivered.
        kwh: u64,
        /// Covered by cancelled guarantees of origin.
        guaranteed: u64,
        /// Covered by purchases.
        purchased: u64,
    },
    /// Two purchases for the kWh nothing else covers.
    Remainders {
        /// The delivery.
        delivery: Place,
    },
    /// More guarantees than the delivery rounded up to whole MWh (§ 30 Abs. 1 Satz 3 HkRNDV).
    Guarantees {
        /// The delivery.
        delivery: Place,
        /// Delivered.
        kwh: u64,
        /// Guarantees, one per MWh.
        guarantees: u64,
    },
    /// A purchased mix holds more renewables than electricity of unknown origin can explain (§ 42 Abs. 5 EnWG).
    Renewables {
        /// The delivery.
        delivery: Place,
        /// The mix's share of renewables.
        share: Decimal,
        /// The most it can be.
        most: Decimal,
    },
    /// More than 10¹² kWh, twice what Germany uses in a year.
    TooMuch,
    /// The label has no such product.
    NoProduct(String),
    /// Every customer has a product, so there is no remaining mix to supply from.
    NoRest,
    /// A building has more tenant electricity than the portfolio, or no electricity at all.
    Tenants {
        /// Tenant electricity of the building.
        tenant_kwh: u64,
        /// Tenant electricity of the portfolio.
        portfolio: u64,
    },
    /// A building got more electricity from the grid than was delivered of what it is supplied with.
    Grid {
        /// What the building got from the grid.
        rest_kwh: u64,
        /// What was delivered.
        delivered: u64,
    },
    /// The residual mix is neither of the portfolio's year nor of the one before (§ 42d Abs. 7 EnWG).
    ResidualYear {
        /// The portfolio's year.
        portfolio: u16,
        /// The residual mix's year.
        residual: u16,
    },
    /// Gas or hydrogen from the residual mix, which the reference figures do not have.
    NoResidual {
        /// The delivery.
        delivery: Place,
        /// The network: `gas` or `hydrogen`.
        network: &'static str,
    },
    /// The German residual mix for deliveries in another member state.
    ResidualAbroad(Country),
    /// Not another member state of the European Union.
    NoMemberState(String),
    /// A state given twice.
    StateTwice(Country),
    /// Guarantees for a source that has none: neither renewable nor low-carbon.
    NoGuarantee {
        /// The delivery.
        delivery: Place,
        /// The source.
        source: &'static str,
    },
    /// CO₂ of guaranteed gas or hydrogen that is negative, above 10,000 g/kWh, or has too many decimals.
    GuaranteeCo2 {
        /// The delivery.
        delivery: Place,
        /// The figure in g/kWh.
        co2: Decimal,
    },
    /// Gas in a delivery from a hydrogen network (§ 42d Abs. 5 Satz 3 EnWG).
    GasAsHydrogen {
        /// The delivery.
        delivery: Place,
        /// The source.
        source: &'static str,
    },
    /// More guarantees for hydrogen than the gas network may carry (§ 42d Abs. 5 Satz 2 EnWG).
    Hydrogen {
        /// The delivery.
        delivery: Place,
        /// Guarantees for hydrogen, one per MWh.
        guarantees: u64,
        /// The most there can be.
        most: u64,
    },
    /// Guarantees for hydrogen from a gas network without the share of hydrogen the network may carry.
    NoHydrogenLimit {
        /// The delivery.
        delivery: Place,
    },
    /// The share of hydrogen a network may carry is no percentage.
    HydrogenLimit {
        /// The delivery.
        delivery: Place,
        /// What was given, in %.
        limit: Decimal,
    },
    /// A renewable or low-carbon share without guarantees of origin (§ 42d Abs. 5 EnWG).
    Unproven {
        /// The delivery.
        delivery: Place,
        /// The source.
        source: &'static str,
    },
    /// A bill without gas or hydrogen.
    EmptyBill,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sum(sum) => write!(f, "the shares of a mix add up to {} %, not 100 %", sum.normalize()),
            Self::Share { share, decimals } => {
                write!(f, "a share of {share} %; it must be from 0 to 100 with at most {decimals} decimals")
            }
            Self::Co2 { co2, decimals } => {
                write!(f, "CO₂ of {co2} g/kWh; it must be from 0 to 10,000 with at most {decimals} decimals")
            }
            Self::SourceTwice(source) => write!(f, "{} is in the mix twice", source),
            Self::Unknown(source) => {
                write!(f, "{} cannot be part of the mix of unknown origin", source)
            }
            Self::Purchase { delivery, source: "tenant_eeg" } => write!(
                f,
                "{}: a purchased mix has tenant_eeg; tenant electricity belongs to the portfolio, not to a delivery",
                delivery
            ),
            Self::Purchase { delivery, source } => write!(
                f,
                "{}: a purchased mix has {}; give it without: every customer gets the EEG-supported share of the \
                 German average (§ 42 Abs. 3a EnWG)",
                delivery, source
            ),
            Self::EegShare(share) => {
                write!(
                    f,
                    "the German average must have an EEG-supported share between 0 and 100 %, not {share} %"
                )
            }
            Self::Country(code) => {
                write!(f, "{code:?} is not a country code of two capital letters, such as \"NO\"")
            }
            Self::GuaranteeCountry { delivery, code } => {
                write!(f, "{}: {}", delivery, Self::Country(code.clone()))
            }
            Self::Name(name) => write!(f, "the name {name:?} is empty or holds control characters"),
            Self::ProductTwice(name) => write!(f, "product {name:?} is there twice"),
            Self::Year { portfolio, reference } => {
                write!(f, "the portfolio is of {portfolio}, the reference figures are of {reference}")
            }
            Self::TooEarly { year, first } => {
                write!(f, "the portfolio is of {year}; the rules computed here begin with {first}")
            }
            Self::Empty => f.write_str("the portfolio has no deliveries"),
            Self::NothingDelivered { delivery } => write!(f, "{}: nothing was delivered", delivery),
            Self::Origins { delivery, kwh, guaranteed, purchased } => {
                let covered = guaranteed.saturating_add(*purchased);
                write!(
                    f,
                    "{}: {kwh} kWh delivered, {guaranteed} kWh covered by guarantees and {purchased} kWh by purchases: ",
                    delivery
                )?;
                if covered < *kwh {
                    write!(f, "{} kWh without origin", kwh - covered)
                } else {
                    write!(f, "{} kWh too many", covered - kwh)
                }
            }
            Self::Remainders { delivery } => {
                write!(f, "{}: only one purchase can be the remainder; give the kWh of the others", delivery)
            }
            Self::Guarantees { delivery, kwh, guarantees } => write!(
                f,
                "{}: {guarantees} guarantees for {kwh} kWh, but only {} can be used",
                delivery,
                kwh.div_ceil(1000)
            ),
            Self::Renewables { delivery, share, most } => write!(
                f,
                "{}: a purchased mix has {share} % renewables; without cancelled guarantees of origin at most {most} % \
                 are possible, the share in electricity of unknown origin (§ 42 Abs. 5 EnWG)",
                delivery
            ),
            Self::TooMuch => f.write_str("more than 1,000,000,000,000 kWh"),
            Self::NoProduct(name) => write!(f, "the label has no product {name:?}"),
            Self::NoRest => {
                f.write_str("every customer has a product: name the one the building is supplied from")
            }
            Self::Tenants { tenant_kwh: 0, .. } => f.write_str("a building without electricity"),
            Self::Tenants { tenant_kwh, portfolio } => write!(
                f,
                "a building with {tenant_kwh} kWh of tenant electricity; the portfolio has {portfolio} kWh"
            ),
            Self::Grid { rest_kwh, delivered } => {
                write!(f, "a building with {rest_kwh} kWh from the grid; only {delivered} kWh were delivered")
            }
            Self::ResidualYear { portfolio, residual } => write!(
                f,
                "the portfolio is of {portfolio}, the residual mix of {residual}; it must be of the same year or the \
                 one before"
            ),
            Self::NoResidual { delivery, network } => write!(
                f,
                "{delivery}: {network} from the residual mix, but the reference figures have none for {network}"
            ),
            Self::ResidualAbroad(country) => write!(
                f,
                "{}: the residual mix given is the German one; give that of {country} as a mix",
                Place::State(*country)
            ),
            Self::NoMemberState(code) => write!(
                f,
                "{code:?} is not the code of another member state of the European Union, such as \"AT\""
            ),
            Self::StateTwice(country) => write!(f, "{} are there twice", Place::State(*country)),
            Self::NoGuarantee { delivery, source } => write!(
                f,
                "{delivery}: guarantees for {source}; there are only such for renewable and low-carbon sources"
            ),
            Self::GuaranteeCo2 { delivery, co2 } => {
                write!(f, "{delivery}: guarantees: {}", Self::Co2 { co2: *co2, decimals: 8 })
            }
            Self::GasAsHydrogen { delivery, source } => write!(
                f,
                "{delivery}: {source} in a delivery from a hydrogen network (§ 42d Abs. 5 Satz 3 EnWG)"
            ),
            Self::Hydrogen { delivery, guarantees, most } => write!(
                f,
                "{delivery}: {guarantees} guarantees for hydrogen, but the gas network may carry only {most} MWh \
                 (§ 42d Abs. 5 Satz 2 EnWG)"
            ),
            Self::NoHydrogenLimit { delivery } => write!(
                f,
                "{delivery}: guarantees for hydrogen from a gas network; give the share of hydrogen it may carry \
                 (§ 42d Abs. 5 Satz 2 EnWG)"
            ),
            Self::HydrogenLimit { delivery, limit } => write!(
                f,
                "{delivery}: a network that may carry {limit} % hydrogen; it must be from 0 to 100 with at most 4 \
                 decimals"
            ),
            Self::Unproven { delivery, source } => write!(
                f,
                "{delivery}: {source} in a purchase; its share needs cancelled guarantees of origin (§ 42d Abs. 5 \
                 EnWG)"
            ),
            Self::EmptyBill => f.write_str("a bill without gas or hydrogen"),
        }
    }
}

impl std::error::Error for Error {}

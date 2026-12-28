use std::fmt;

use rust_decimal::Decimal;

use crate::Source;

/// Why there is no label. The message names the delivery, the figure and the amount.
///
/// `delivery` is a product's name, or `None` for the rest.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The shares of a mix do not add up to 100 %.
    Sum(Decimal),
    /// A share is negative, above 100 %, or has more than four decimals.
    Share(Decimal),
    /// CO₂ is negative, above 10,000 g/kWh, or has more than four decimals.
    Co2(Decimal),
    /// A mix names a source twice.
    SourceTwice(Source),
    /// EEG-supported or tenant electricity in the mix of unknown origin.
    Unknown(Source),
    /// EEG-supported or tenant electricity in a purchased mix.
    Purchase {
        /// The delivery.
        delivery: Option<String>,
        /// The source.
        source: Source,
    },
    /// The German average has no EEG-supported share, or nothing else.
    EegShare(Decimal),
    /// Not the two capital letters of ISO 3166-1.
    Country(String),
    /// Guarantees from something that is not such a code.
    GuaranteeCountry {
        /// The delivery.
        delivery: Option<String>,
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
    /// Neither a rest nor a product.
    Empty,
    /// Nothing was delivered: 0 kWh.
    NothingDelivered {
        /// The delivery.
        delivery: Option<String>,
    },
    /// Guarantees and purchases do not add up to the delivered kWh.
    Origins {
        /// The delivery.
        delivery: Option<String>,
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
        delivery: Option<String>,
    },
    /// More guarantees than the delivery rounded up to whole MWh (§ 30 Abs. 1 Satz 3 HkRNDV).
    Guarantees {
        /// The delivery.
        delivery: Option<String>,
        /// Delivered.
        kwh: u64,
        /// Guarantees, one per MWh.
        guarantees: u64,
    },
    /// A purchased mix holds more renewables than electricity of unknown origin can explain (§ 42 Abs. 5 EnWG).
    Renewables {
        /// The delivery.
        delivery: Option<String>,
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
}

struct Name<'a>(&'a Option<String>);

impl fmt::Display for Name<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Some(name) => write!(f, "product {name:?}"),
            None => f.write_str("the rest"),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sum(sum) => write!(f, "the shares of a mix add up to {} %, not 100 %", sum.normalize()),
            Self::Share(share) => {
                write!(f, "a share of {share} %; it must be from 0 to 100 with at most four decimals")
            }
            Self::Co2(co2) => {
                write!(f, "CO₂ of {co2} g/kWh; it must be from 0 to 10,000 with at most four decimals")
            }
            Self::SourceTwice(source) => write!(f, "{} is in the mix twice", source.key()),
            Self::Unknown(source) => {
                write!(f, "{} cannot be part of the mix of unknown origin", source.key())
            }
            Self::Purchase { delivery, source: Source::TenantEeg } => write!(
                f,
                "{}: a purchased mix has tenant_eeg; tenant electricity belongs to the portfolio, not to a delivery",
                Name(delivery)
            ),
            Self::Purchase { delivery, source } => write!(
                f,
                "{}: a purchased mix has {}; give it without: every customer gets the EEG-supported share of the \
                 German average (§ 42 Abs. 3a EnWG)",
                Name(delivery),
                source.key()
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
                write!(f, "{}: {}", Name(delivery), Self::Country(code.clone()))
            }
            Self::Name(name) => write!(f, "the name {name:?} is empty or holds control characters"),
            Self::ProductTwice(name) => write!(f, "product {name:?} is there twice"),
            Self::Year { portfolio, reference } => {
                write!(f, "the portfolio is of {portfolio}, the reference figures are of {reference}")
            }
            Self::Empty => f.write_str("the portfolio has neither a rest nor a product"),
            Self::NothingDelivered { delivery } => write!(f, "{}: nothing was delivered", Name(delivery)),
            Self::Origins { delivery, kwh, guaranteed, purchased } => {
                let covered = guaranteed.saturating_add(*purchased);
                write!(
                    f,
                    "{}: {kwh} kWh delivered, {guaranteed} kWh covered by guarantees and {purchased} kWh by purchases: ",
                    Name(delivery)
                )?;
                if covered < *kwh {
                    write!(f, "{} kWh without origin", kwh - covered)
                } else {
                    write!(f, "{} kWh too many", covered - kwh)
                }
            }
            Self::Remainders { delivery } => {
                write!(
                    f,
                    "{}: only one purchase can be the remainder; give the kWh of the others",
                    Name(delivery)
                )
            }
            Self::Guarantees { delivery, kwh, guarantees } => write!(
                f,
                "{}: {guarantees} guarantees for {kwh} kWh, but only {} can be used",
                Name(delivery),
                kwh.div_ceil(1000)
            ),
            Self::Renewables { delivery, share, most } => write!(
                f,
                "{}: a purchased mix has {share} % renewables; without cancelled guarantees of origin at most {most} % \
                 are possible, the share in electricity of unknown origin (§ 42 Abs. 5 EnWG)",
                Name(delivery)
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
        }
    }
}

impl std::error::Error for Error {}

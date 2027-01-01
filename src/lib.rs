//! The German electricity label (Stromkennzeichnung, § 42 EnWG), and in [`gas`] the label for gas and hydrogen (§ 42d).
//!
//! From what a supplier delivered and purchased in a year, this crate computes every energy mix the supplier must
//! publish, with CO₂ and radioactive waste per kWh and shares that add up to 100 %.
//!
//! 1. [`Reference`]: the year's published figures, the German average and the mix of unknown origin.
//! 2. [`Portfolio`]: what was delivered, as [`Delivery`] by product and for the rest, and where it was from.
//! 3. [`Portfolio::label`]: the finished [`Label`]. [`Label::bill`] picks the mixes for a customer's bill,
//!    [`Label::tenants`] computes a building with tenant electricity, [`Label::unknown`] names the mix of unknown origin,
//!    [`Label::register`] gives the three figures for the register of guarantees of origin.
//!
//! ```
//! use rust_decimal_macros::dec;
//! use stromkennzeichnung::Source::{Coal, Eeg, Renewable};
//! use stromkennzeichnung::{Delivery, Error, Mix, Origin, Portfolio, Reference};
//!
//! // Simplified figures.
//! let german = Mix::new([(Coal, dec!(49.1)), (Eeg, dec!(50.9))], dec!(300))?;
//! let unknown = Mix::new([(Coal, dec!(98)), (Renewable, dec!(2))], dec!(775))?;
//! let reference = Reference::new(2025, "example", german, unknown)?;
//!
//! let label = Portfolio::new(2025)
//!     .rest(Delivery::new(500_000).remainder(Origin::Unknown))
//!     .product("Ökostrom", Delivery::new(500_000).guarantees("NO", 500))
//!     .label(&reference)?;
//!
//! let green = label.product("Ökostrom").unwrap();
//! assert_eq!(green.share(Renewable).unwrap().percent, dec!(49.1)); // guaranteed
//! assert_eq!(green.share(Eeg).unwrap().percent, dec!(50.9)); // every customer's EEG-supported share
//! assert_eq!(label.remaining().unwrap().co2(), dec!(381));
//! # Ok::<(), Error>(())
//! ```
//!
//! Input that does not add up is an [`Error`] that names the delivery, the figure and the amount. Names are returned as
//! given: escape them for HTML.
//!
//! With the feature `serde`, input and label are JSON or any other self-describing format of `serde`.
//!
//! The website explains [the label](https://hupe1980.github.io/stromkennzeichnung/docs/electricity-label/) and
//! [the rules](https://hupe1980.github.io/stromkennzeichnung/docs/rules/) behind the figures. Not legal advice.
#![forbid(unsafe_code)]
#![cfg_attr(docsrs, feature(doc_cfg))]

mod error;
pub mod gas;
#[cfg(feature = "serde")]
mod json;
mod label;
mod mix;
mod portfolio;
mod round;

pub use error::{Error, Place};
#[cfg(feature = "serde")]
pub use json::Case;
pub use label::{CountryShare, Label, LabelMix, MixKind, Register, Share};
pub use mix::{Country, Mix, Reference, Source};
pub use portfolio::{Delivery, Origin, Portfolio};
/// The decimal type of shares, CO₂ and waste.
pub use rust_decimal::Decimal;

#[cfg(all(doctest, feature = "serde"))]
mod pages {
    #[doc = include_str!("../README.md")]
    struct Readme;
    #[doc = include_str!("../site/content/docs/getting-started.md")]
    struct GettingStarted;
    #[doc = include_str!("../site/content/docs/getting-started.de.md")]
    struct ErsteSchritte;
    #[doc = include_str!("../site/content/docs/data.md")]
    struct Data;
    #[doc = include_str!("../site/content/docs/data.de.md")]
    struct Daten;
    #[doc = include_str!("../site/content/docs/gas.md")]
    struct Gas;
    #[doc = include_str!("../site/content/docs/gas.de.md")]
    struct GasDeutsch;
}

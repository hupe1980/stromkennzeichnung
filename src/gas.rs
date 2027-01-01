//! The label for gas and hydrogen (Gas- und Wasserstoffkennzeichnung, § 42d EnWG, in force since 2027-01-01).
//!
//! A supplier owes two kinds of mixes, each with its CO₂:
//!
//! - **On every bill, what this customer got** in the billed period, by contract: [`bill`].
//! - **Once a year, what all customers got** in the last calendar year, in Germany and, where the supplier is active in
//!   other member states, in all of them: [`Portfolio::label`].
//!
//! ```
//! use rust_decimal_macros::dec;
//! use stromkennzeichnung::gas::{self, Delivery, Evidence, Mix, Origin, Portfolio, Reference};
//! use stromkennzeichnung::gas::Source::{OtherGas, RenewableGas};
//! use stromkennzeichnung::Error;
//!
//! let biomethane = Mix::of(RenewableGas, dec!(0))?;
//! let natural_gas = Mix::of(OtherGas, dec!(181.4))?;
//!
//! // A customer's bill: 3,000 kWh of natural gas, then 9,000 kWh of a tariff with 10 % biomethane.
//! let tariff = Mix::blend([(dec!(10), biomethane), (dec!(90), natural_gas)])?;
//! let bill = gas::bill([(3_000, natural_gas), (9_000, tariff)])?;
//! assert_eq!(bill.share(RenewableGas).percent, dec!(7.5));
//! assert_eq!(bill.co2(), dec!(168));
//!
//! // The supplier's year. What nobody can prove the origin of takes the residual mix.
//! let reference = Reference::new(2026, "example", Evidence::NotYet).gas(natural_gas);
//! let label = Portfolio::new(2026)
//!     .product("Erdgas", Delivery::gas(900_000_000).remainder(Origin::Residual))
//!     .product("Biogas 10", Delivery::gas(100_000_000).purchase(10_000_000, biomethane).remainder(Origin::Residual))
//!     .label(&reference)?;
//! assert_eq!(label.germany().share(RenewableGas).percent, dec!(1.0));
//! # Ok::<(), Error>(())
//! ```
//!
//! # What the law leaves open
//!
//! It sets no method. Shares are shown as on the electricity label: one decimal, adding up to 100 %. It gives no
//! CO₂ figures either, so every mix brings its own. Gas is billed by its gross calorific value (Brennwert): give CO₂
//! per kWh of that, 181.4 g for natural gas by the standard values of the EBeV 2030, not the 201 g per kWh of net
//! calorific value.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use rust_decimal::Decimal;

use crate::mix::{check_name, scaled};
use crate::portfolio::MOST_KWH;
use crate::round::{close, decimal, percent, round};
use crate::{Error, Place};

#[cfg(feature = "serde")]
mod json;
#[cfg(feature = "serde")]
pub use json::Case;

/// Decimals a share or a CO₂ figure may have. Twice those of a published figure, so that a blend stays exact.
const DECIMALS: u32 = 8;
/// 100 % in the integers used inside.
const HUNDRED: i128 = 10_000_000_000;
/// A gram of CO₂ per kWh, likewise.
const GRAM: i128 = 100_000_000;
/// § 42d is in force since 2027-01-01 and asks for the calendar year before.
const FIRST_YEAR: u16 = 2026;
/// The member states of the European Union other than Germany.
const MEMBER_STATES: [&str; 26] = [
    "AT", "BE", "BG", "CY", "CZ", "DK", "EE", "ES", "FI", "FR", "GR", "HR", "HU", "IE", "IT", "LT", "LU",
    "LV", "MT", "NL", "PL", "PT", "RO", "SE", "SI", "SK",
];

/// A category of § 42d Abs. 2 EnWG, in the statute's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "snake_case"))]
pub enum Source {
    /// Gas aus erneuerbaren Quellen: landfill gas, sewage gas, biomethane, and synthetic methane from renewable
    /// hydrogen.
    RenewableGas,
    /// Kohlenstoffarmes Gas (§ 3 Nr. 63a EnWG)
    LowCarbonGas,
    /// Every other gas, natural gas above all.
    OtherGas,
    /// Wasserstoff aus erneuerbaren Quellen: by electrolysis from renewable electricity, or from biomass.
    RenewableHydrogen,
    /// Kohlenstoffarmer Wasserstoff (§ 3 Nr. 63b EnWG)
    LowCarbonHydrogen,
    /// Every other hydrogen.
    OtherHydrogen,
}

use Source::{LowCarbonHydrogen, OtherGas, OtherHydrogen, RenewableHydrogen};

impl Source {
    /// All categories, in the order of a label.
    pub const ALL: [Self; 6] = [
        Self::RenewableGas,
        Self::LowCarbonGas,
        Self::OtherGas,
        Self::RenewableHydrogen,
        Self::LowCarbonHydrogen,
        Self::OtherHydrogen,
    ];

    /// The name in JSON and in error messages.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::RenewableGas => "renewable_gas",
            Self::LowCarbonGas => "low_carbon_gas",
            Self::OtherGas => "other_gas",
            Self::RenewableHydrogen => "renewable_hydrogen",
            Self::LowCarbonHydrogen => "low_carbon_hydrogen",
            Self::OtherHydrogen => "other_hydrogen",
        }
    }

    /// The statute's name, as a label prints it.
    ///
    /// For the two residual categories it is, but for hyphens, also the wording that may stand alone until
    /// 2027-06-30 (Abs. 7 Satz 2).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::RenewableGas => "Gas aus erneuerbaren Quellen",
            Self::LowCarbonGas => "Kohlenstoffarmes Gas",
            Self::OtherGas => {
                "Gas aus nicht-erneuerbaren und aus nicht-kohlenstoffarmen Quellen in einem Restenergieträgermix"
            }
            Self::RenewableHydrogen => "Wasserstoff aus erneuerbaren Quellen",
            Self::LowCarbonHydrogen => "Kohlenstoffarmer Wasserstoff",
            Self::OtherHydrogen => {
                "Wasserstoff aus nicht-erneuerbaren und aus nicht-kohlenstoffarmen Quellen in einem \
                 Restenergieträgermix"
            }
        }
    }

    /// Short enough for a table of 80 columns.
    const fn short(self) -> &'static str {
        match self {
            Self::OtherGas => "Sonstiges Gas (Restmix)",
            Self::OtherHydrogen => "Sonstiger Wasserstoff (Restmix)",
            other => other.name(),
        }
    }

    const fn is_hydrogen(self) -> bool {
        matches!(self, RenewableHydrogen | LowCarbonHydrogen | OtherHydrogen)
    }

    /// Renewable or low-carbon: what guarantees of origin exist for.
    const fn is_proven(self) -> bool {
        !matches!(self, OtherGas | OtherHydrogen)
    }
}

/// A mix of gas and hydrogen with its CO₂. The shares add up to exactly 100 %.
///
/// Shares are by energy, not by volume: hydrogen has about a third of the energy of natural gas per cubic metre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mix {
    shares: [i128; 6],
    co2: i128,
}

impl Mix {
    /// A mix from shares in % and CO₂ in g/kWh. Sources left out have 0 %.
    ///
    /// # Errors
    ///
    /// Shares that do not add up to 100 %, a source named twice, and figures that are negative, too large or
    /// have more than eight decimals.
    pub fn new(
        shares: impl IntoIterator<Item = (Source, Decimal)>,
        co2_g_per_kwh: Decimal,
    ) -> Result<Self, Error> {
        let mut seen = BTreeSet::new();
        let mut all = [0; 6];
        for (source, share) in shares {
            if !seen.insert(source) {
                return Err(Error::SourceTwice(source.key()));
            }
            all[source as usize] = scaled_share(share)?;
        }
        check_sum(all.iter().sum())?;
        Ok(Self { shares: all, co2: scaled_co2(co2_g_per_kwh)? })
    }

    /// Gas or hydrogen from one source.
    ///
    /// # Errors
    ///
    /// A CO₂ figure that is negative, above 10,000 g/kWh or has more than eight decimals.
    pub fn of(source: Source, co2_g_per_kwh: Decimal) -> Result<Self, Error> {
        Self::new([(source, Decimal::ONE_HUNDRED)], co2_g_per_kwh)
    }

    /// A tariff made of several mixes, each with its share in %, such as 10 % biomethane and 90 % natural gas.
    ///
    /// # Errors
    ///
    /// Shares that do not add up to 100 %, and a result with more than eight decimals: nothing is rounded here.
    pub fn blend(parts: impl IntoIterator<Item = (Decimal, Self)>) -> Result<Self, Error> {
        let (mut sum, mut shares, mut co2) = (0, [0; 6], 0);
        for (percent, mix) in parts {
            let part = scaled_share(percent)?;
            sum += part;
            check_most(sum)?;
            for (all, share) in shares.iter_mut().zip(mix.shares) {
                *all += part * share;
            }
            co2 += part * mix.co2;
        }
        check_sum(sum)?;
        let exact = |value: i128| (value % HUNDRED == 0).then_some(value / HUNDRED);
        for share in &mut shares {
            *share = exact(*share)
                .ok_or(Error::Share { share: unscaled(*share / HUNDRED), decimals: DECIMALS })?;
        }
        let co2 = exact(co2).ok_or(Error::Co2 { co2: unscaled(co2 / HUNDRED), decimals: DECIMALS })?;
        Ok(Self { shares, co2 })
    }

    /// The share of a source in %.
    #[must_use]
    pub fn share(&self, source: Source) -> Decimal {
        unscaled(self.shares[source as usize])
    }

    /// CO₂ in g/kWh.
    #[must_use]
    pub fn co2(&self) -> Decimal {
        unscaled(self.co2)
    }

    fn sources(&self) -> impl Iterator<Item = Source> + '_ {
        Source::ALL.into_iter().filter(|&source| self.shares[source as usize] != 0)
    }
}

fn scaled_share(share: Decimal) -> Result<i128, Error> {
    scaled(share, DECIMALS, HUNDRED).ok_or(Error::Share { share, decimals: DECIMALS })
}

fn scaled_co2(co2: Decimal) -> Result<i128, Error> {
    scaled(co2, DECIMALS, 10_000 * GRAM).ok_or(Error::Co2 { co2, decimals: DECIMALS })
}

fn unscaled(value: i128) -> Decimal {
    decimal(value, DECIMALS).normalize()
}

fn check_sum(sum: i128) -> Result<(), Error> {
    if sum == HUNDRED { Ok(()) } else { Err(Error::Sum(unscaled(sum))) }
}

/// Stops a sum that is already too large, before it can overflow.
fn check_most(sum: i128) -> Result<(), Error> {
    if sum <= HUNDRED { Ok(()) } else { check_sum(sum) }
}

/// Whether renewable and low-carbon shares need guarantees of origin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "snake_case"))]
pub enum Evidence {
    /// They do: the Umweltbundesamt's register for gas is running (§ 42d Abs. 5 EnWG), or the Umweltbundesamt has
    /// named another system whose certificates take their place (Abs. 6).
    Required,
    /// Neither is the case (Abs. 5 Satz 4): a supplier may state what it purchased.
    NotYet,
}

/// The figures that every supplier needs: the residual mix (Restenergieträgermix) for what has no proof of origin.
///
/// Until 2027-06-30 the statute's fixed wording may stand instead (Abs. 7 Satz 2): give
/// [`Mix::of`] [`Source::OtherGas`], whose [`Source::name`] is that wording.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[must_use]
pub struct Reference {
    year: u16,
    source: String,
    evidence: Evidence,
    gas: Option<Mix>,
    hydrogen: Option<Mix>,
}

impl Reference {
    /// `year` is the year the residual mix describes; `source` says where it is from, and the label repeats it.
    pub fn new(year: u16, source: impl Into<String>, evidence: Evidence) -> Self {
        Self { year, source: source.into(), evidence, gas: None, hydrogen: None }
    }

    /// The residual mix of gas.
    pub fn gas(mut self, residual: Mix) -> Self {
        self.gas = Some(residual);
        self
    }

    /// The residual mix of hydrogen from hydrogen networks.
    pub fn hydrogen(mut self, residual: Mix) -> Self {
        self.hydrogen = Some(residual);
        self
    }
}

/// Where purchased gas or hydrogen is from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// No proof of origin can be had: it takes the residual mix (§ 42d Abs. 7 EnWG).
    Residual,
    /// The mix the seller passed on. Once [`Evidence::Required`], renewable and low-carbon shares in Germany need
    /// [`Delivery::guarantees`] instead.
    Mix(Mix),
    /// Bought on a gas exchange, or from a supplier outside the European Union: the figures it published for the
    /// last calendar year (Abs. 1 Satz 3). They need no guarantees.
    Exchange(Mix),
}

impl From<Mix> for Origin {
    fn from(mix: Mix) -> Self {
        Self::Mix(mix)
    }
}

/// The network a delivery is from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "snake_case"))]
enum Network {
    Gas,
    Hydrogen,
}

impl Network {
    const fn key(self) -> &'static str {
        match self {
            Self::Gas => "gas",
            Self::Hydrogen => "hydrogen",
        }
    }
}

/// Guarantees of origin of one source and one CO₂ figure.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Guarantees {
    mwh: u64,
    source: Source,
    co2: Decimal,
}

/// What end customers got in the year, and where it was from.
///
/// Guarantees and purchases must cover the delivered kWh exactly.
///
/// ```
/// use rust_decimal_macros::dec;
/// use stromkennzeichnung::gas::{Delivery, Origin, Source::RenewableGas};
///
/// // 10 MWh of biomethane by guarantees of origin; no proof for the other 90,500 kWh.
/// let delivery = Delivery::gas(100_500).guarantees(RenewableGas, 10, dec!(0)).remainder(Origin::Residual);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use]
pub struct Delivery {
    network: Network,
    kwh: u64,
    guarantees: Vec<Guarantees>,
    hydrogen_limit: Option<Decimal>,
    /// `None` stands for the kWh nothing else covers.
    purchases: Vec<(Option<u64>, Origin)>,
}

impl Delivery {
    /// kWh delivered to end customers from gas networks, blended hydrogen included.
    pub fn gas(kwh: u64) -> Self {
        Self::new(Network::Gas, kwh)
    }

    /// kWh delivered to end customers from networks that carry hydrogen alone.
    pub fn hydrogen(kwh: u64) -> Self {
        Self::new(Network::Hydrogen, kwh)
    }

    fn new(network: Network, kwh: u64) -> Self {
        Self { network, kwh, guarantees: Vec::new(), hydrogen_limit: None, purchases: Vec::new() }
    }

    /// Guarantees of origin cancelled for this delivery, or the certificates the Umweltbundesamt accepts in their
    /// place: one per MWh, and the CO₂ of this gas in g/kWh.
    ///
    /// They may exceed the delivery by less than 1 MWh.
    pub fn guarantees(mut self, source: Source, mwh: u64, co2_g_per_kwh: Decimal) -> Self {
        let co2 = co2_g_per_kwh.normalize();
        match self.guarantees.iter_mut().find(|known| known.source == source && known.co2 == co2) {
            Some(known) => known.mwh = known.mwh.saturating_add(mwh),
            None => self.guarantees.push(Guarantees { mwh, source, co2 }),
        }
        self
    }

    /// The share of hydrogen in % of the energy that the gas network may carry by its technical rules. Needed
    /// with guarantees for hydrogen, which count up to it (§ 42d Abs. 5 Satz 2 EnWG).
    pub fn hydrogen_limit(mut self, percent: Decimal) -> Self {
        self.hydrogen_limit = Some(percent);
        self
    }

    /// Gas or hydrogen for the kWh that no guarantee covers.
    pub fn purchase(mut self, kwh: u64, origin: impl Into<Origin>) -> Self {
        self.purchases.push((Some(kwh), origin.into()));
        self
    }

    /// The origin of all kWh that neither a guarantee nor another purchase covers. Can be said once.
    pub fn remainder(mut self, origin: impl Into<Origin>) -> Self {
        self.purchases.push((None, origin.into()));
        self
    }
}

/// Everything a supplier delivered to end customers in a calendar year.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use]
pub struct Portfolio {
    year: u16,
    products: Vec<(String, Delivery)>,
    abroad: Vec<(String, Delivery)>,
}

impl Portfolio {
    /// An empty portfolio of a calendar year, 2026 or later.
    pub fn new(year: u16) -> Self {
        Self { year, products: Vec::new(), abroad: Vec::new() }
    }

    /// What customers in Germany got under a tariff, by the name they know.
    pub fn product(mut self, name: impl Into<String>, delivery: Delivery) -> Self {
        self.products.push((name.into(), delivery));
        self
    }

    /// What customers in another member state got, by the state's code, such as `"AT"`.
    ///
    /// The rules on proof are that state's own, so renewable shares are taken as given.
    pub fn abroad(mut self, state: impl Into<String>, delivery: Delivery) -> Self {
        self.abroad.push((state.into(), delivery));
        self
    }

    /// The supplier's label for the year.
    ///
    /// # Errors
    ///
    /// Whatever does not add up, by name and amount: see [`Error`].
    pub fn label(&self, reference: &Reference) -> Result<Label, Error> {
        if self.year < FIRST_YEAR {
            return Err(Error::TooEarly { year: self.year, first: FIRST_YEAR });
        }
        check_name(&reference.source)?;
        if reference.year != self.year && reference.year != self.year - 1 {
            return Err(Error::ResidualYear { portfolio: self.year, residual: reference.year });
        }
        let deliveries = self.products.iter().chain(&self.abroad);
        let kwh = deliveries.fold(0, |sum, (_, delivery)| sum + u128::from(delivery.kwh));
        if kwh > u128::from(MOST_KWH) {
            return Err(Error::TooMuch);
        }
        if self.products.is_empty() {
            return Err(Error::Empty);
        }

        let (mut germany, mut products, mut names) = (Supply::default(), Vec::new(), BTreeMap::new());
        for (i, (name, delivery)) in self.products.iter().enumerate() {
            check_name(name)?;
            if names.insert(name.clone(), i).is_some() {
                return Err(Error::ProductTwice(name.clone()));
            }
            let supply = Supply::new(&Place::Product(name.clone()), delivery, reference)?;
            germany.add(&supply);
            products.push(supply.show(MixKind::Product, Some(name)));
        }
        let (mut all, mut states) = (germany.clone(), BTreeSet::new());
        for (code, delivery) in &self.abroad {
            if !MEMBER_STATES.contains(&code.as_str()) {
                return Err(Error::NoMemberState(code.clone()));
            }
            let state = code.parse()?;
            if !states.insert(state) {
                return Err(Error::StateTwice(state));
            }
            all.add(&Supply::new(&Place::State(state), delivery, reference)?);
        }
        let guaranteed = Source::ALL.into_iter().zip(germany.guaranteed);
        let guaranteed = guaranteed.filter(|&(_, kwh)| kwh > 0);
        Ok(Label {
            year: self.year,
            source: reference.source.clone(),
            germany: germany.show(MixKind::Germany, None),
            all_states: (!states.is_empty()).then(|| all.show(MixKind::AllStates, None)),
            guaranteed: guaranteed.map(|(source, kwh)| Guaranteed { source, kwh }).collect(),
            products,
            names,
        })
    }
}

/// The mix of one customer's bill (§ 42d Abs. 1 Satz 1, Abs. 3 Satz 1 EnWG): the kWh billed, each with the mix its
/// contract promises.
///
/// One part is enough for a customer with one tariff; a change of tariff within the period makes two.
///
/// # Errors
///
/// Nothing billed, or more than 10¹² kWh.
pub fn bill(parts: impl IntoIterator<Item = (u64, Mix)>) -> Result<LabelMix, Error> {
    let mut all = Supply::default();
    for (kwh, mix) in parts {
        // Gas with hydrogen in it is a blend; hydrogen alone comes from a network of its own.
        let network = if mix.sources().all(Source::is_hydrogen) { Network::Hydrogen } else { Network::Gas };
        let mut part = Supply::default();
        part.take(kwh, &mix);
        part.leave(network);
        all.add(&part);
        if all.kwh > i128::from(MOST_KWH) {
            return Err(Error::TooMuch);
        }
    }
    if all.kwh == 0 {
        return Err(Error::EmptyBill);
    }
    Ok(all.show(MixKind::Bill, None))
}

/// Deliveries as sums.
#[derive(Clone, Debug, Default)]
struct Supply {
    kwh: i128,
    /// kWh × share, by source; together `kwh × HUNDRED`.
    parts: [i128; 6],
    /// kWh × CO₂, in units of `Mix::co2`.
    co2: i128,
    /// kWh covered by guarantees, by source.
    guaranteed: [u64; 6],
    /// `kwh` and `parts` of what came from gas networks.
    gas_kwh: i128,
    gas_parts: [i128; 6],
}

impl Supply {
    fn new(place: &Place, delivery: &Delivery, reference: &Reference) -> Result<Self, Error> {
        let (kwh, network) = (delivery.kwh, delivery.network);
        let name = || place.clone();
        if kwh == 0 {
            return Err(Error::NothingDelivered { delivery: name() });
        }
        let mut supply = Self::default();

        let count = |hydrogen: bool| {
            let counted = delivery.guarantees.iter().filter(|g| !hydrogen || g.source.is_hydrogen());
            counted.fold(0, |sum: u64, g| sum.saturating_add(g.mwh))
        };
        let (guarantees, for_hydrogen) = (count(false), count(true));
        if guarantees > kwh.div_ceil(1000) {
            return Err(Error::Guarantees { delivery: name(), kwh, guarantees });
        }
        if let Some(most) = hydrogen_mwh(place, delivery)? {
            if for_hydrogen > most {
                return Err(Error::Hydrogen { delivery: name(), guarantees: for_hydrogen, most });
            }
        } else if network == Network::Gas && for_hydrogen > 0 {
            return Err(Error::NoHydrogenLimit { delivery: name() });
        }
        // The last guarantee may cover less than its MWh. It is taken from the largest entry, whatever the order.
        let over = guarantees.saturating_mul(1000).saturating_sub(kwh);
        let largest = delivery.guarantees.iter().max();
        for entry in &delivery.guarantees {
            let &Guarantees { mwh, source, co2 } = entry;
            if !source.is_proven() {
                return Err(Error::NoGuarantee { delivery: name(), source: source.key() });
            }
            if network == Network::Hydrogen && !source.is_hydrogen() {
                return Err(Error::GasAsHydrogen { delivery: name(), source: source.key() });
            }
            let mix = Mix::of(source, co2).map_err(|_| Error::GuaranteeCo2 { delivery: name(), co2 })?;
            let covered = mwh * 1000 - if Some(entry) == largest { over } else { 0 };
            supply.guaranteed[source as usize] += covered;
            supply.take(covered, &mix);
        }

        if delivery.purchases.iter().filter(|(kwh, _)| kwh.is_none()).count() > 1 {
            return Err(Error::Remainders { delivery: name() });
        }
        let guaranteed = supply.guaranteed.iter().sum::<u64>();
        let purchased = delivery.purchases.iter().filter_map(|(kwh, _)| *kwh).fold(0, u64::saturating_add);
        let covered = guaranteed.saturating_add(purchased);
        let has_remainder = delivery.purchases.iter().any(|(kwh, _)| kwh.is_none());
        if covered > kwh || (covered < kwh && !has_remainder) {
            return Err(Error::Origins { delivery: name(), kwh, guaranteed, purchased });
        }
        for (part, origin) in &delivery.purchases {
            let mix = match (origin, place) {
                (Origin::Residual, Place::State(state)) => return Err(Error::ResidualAbroad(*state)),
                (Origin::Residual, _) => match network {
                    Network::Gas => reference.gas,
                    Network::Hydrogen => reference.hydrogen,
                }
                .ok_or_else(|| Error::NoResidual { delivery: name(), network: network.key() })?,
                (Origin::Mix(mix), place) => {
                    let needs = reference.evidence == Evidence::Required && !matches!(place, Place::State(_));
                    if let Some(source) = mix.sources().find(|source| needs && source.is_proven()) {
                        return Err(Error::Unproven { delivery: name(), source: source.key() });
                    }
                    *mix
                }
                (Origin::Exchange(mix), _) => *mix,
            };
            if let Some(source) = mix.sources().find(|s| network == Network::Hydrogen && !s.is_hydrogen()) {
                return Err(Error::GasAsHydrogen { delivery: name(), source: source.key() });
            }
            supply.take(part.unwrap_or(kwh - covered), &mix);
        }
        supply.leave(network);
        Ok(supply)
    }

    fn take(&mut self, kwh: u64, mix: &Mix) {
        let kwh = i128::from(kwh);
        self.kwh += kwh;
        for (part, share) in self.parts.iter_mut().zip(mix.shares) {
            *part += kwh * share;
        }
        self.co2 += kwh * mix.co2;
    }

    /// Notes the network that everything taken so far came from.
    fn leave(&mut self, network: Network) {
        if network == Network::Gas {
            (self.gas_kwh, self.gas_parts) = (self.kwh, self.parts);
        }
    }

    fn add(&mut self, other: &Self) {
        self.kwh += other.kwh;
        self.co2 += other.co2;
        self.gas_kwh += other.gas_kwh;
        for i in 0..self.parts.len() {
            self.parts[i] += other.parts[i];
            self.guaranteed[i] += other.guaranteed[i];
            self.gas_parts[i] += other.gas_parts[i];
        }
    }

    fn show(&self, kind: MixKind, product: Option<&str>) -> LabelMix {
        let whole = self.kwh * HUNDRED;
        let share = |(source, tenths)| Share {
            source,
            percent: percent(tenths),
            exact: decimal(round(self.parts[source as usize], whole, 28), 26).normalize(),
        };
        let shares = Source::ALL.into_iter().zip(close(&self.parts, whole, None)).map(share).collect();

        let blended = Source::ALL.iter().any(|&s| s.is_hydrogen() && self.gas_parts[s as usize] > 0);
        let hydrogen = blended.then(|| {
            // Closed as the table is, so that both show the same figures where all came from gas networks.
            let closed = close(&self.gas_parts, self.gas_kwh * HUNDRED, None);
            let (renewable, low_carbon) =
                (closed[RenewableHydrogen as usize], closed[LowCarbonHydrogen as usize]);
            BlendedHydrogen {
                percent: percent(renewable + low_carbon + closed[OtherHydrogen as usize]),
                renewable_percent: percent(renewable),
                low_carbon_percent: percent(low_carbon),
            }
        });
        LabelMix {
            kind,
            product: product.map(str::to_owned),
            kwh: u64::try_from(self.kwh).unwrap_or(u64::MAX),
            shares,
            co2: decimal(round(self.co2, self.kwh * GRAM, 0), 0),
            hydrogen,
        }
    }
}

/// The most MWh of hydrogen a gas network may carry for the delivery, rounded up as guarantees are.
fn hydrogen_mwh(place: &Place, delivery: &Delivery) -> Result<Option<u64>, Error> {
    let Some(limit) = delivery.hydrogen_limit.filter(|_| delivery.network == Network::Gas) else {
        return Ok(None);
    };
    let share = scaled(limit, 4, 1_000_000).and_then(|share| u128::try_from(share).ok());
    let share = share.ok_or_else(|| Error::HydrogenLimit { delivery: place.clone(), limit })?;
    let mwh = (u128::from(delivery.kwh) * share).div_ceil(1_000_000 * 1000);
    Ok(Some(u64::try_from(mwh).unwrap_or(u64::MAX)))
}

/// What a mix describes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize), serde(rename_all = "snake_case"))]
pub enum MixKind {
    /// Everything the supplier delivered in Germany in the year.
    Germany,
    /// Everything it delivered in all member states where it is active, Germany included.
    AllStates,
    /// One tariff over the year: for the report to the Umweltbundesamt, not for a bill.
    Product,
    /// What one customer got in the billed period.
    Bill,
}

impl MixKind {
    /// The name in JSON.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Germany => "germany",
            Self::AllStates => "all_states",
            Self::Product => "product",
            Self::Bill => "bill",
        }
    }

    /// The German name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Germany => "Lieferantenbezogener Energieträgermix in Deutschland",
            Self::AllStates => "Lieferantenbezogener Energieträgermix in allen Mitgliedstaaten",
            Self::Product | Self::Bill => "Produktspezifischer Energieträgermix",
        }
    }

    /// The sentence that asks for it.
    #[must_use]
    pub const fn basis(self) -> &'static str {
        match self {
            Self::Germany => "§ 42d Abs. 1 Satz 2 Nr. 1 EnWG",
            Self::AllStates => "§ 42d Abs. 1 Satz 2 Nr. 2 EnWG",
            Self::Product => "§ 42d Abs. 8 Satz 1 EnWG",
            Self::Bill => "§ 42d Abs. 1 Satz 1 EnWG",
        }
    }
}

/// A source's share of a mix, in %.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[non_exhaustive]
pub struct Share {
    /// The source.
    pub source: Source,
    /// What the label shows, with one decimal. The shares of a mix add up to exactly 100.
    pub percent: Decimal,
    /// Not rounded, to 26 decimals.
    pub exact: Decimal,
}

/// The hydrogen blended into gas, in % of what came from gas networks (§ 42d Abs. 2 Satz 4 EnWG).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[non_exhaustive]
pub struct BlendedHydrogen {
    /// All of it.
    pub percent: Decimal,
    /// Hydrogen from renewable sources.
    pub renewable_percent: Decimal,
    /// Low-carbon hydrogen.
    pub low_carbon_percent: Decimal,
}

/// One mix of the label for gas and hydrogen, ready to print.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LabelMix {
    kind: MixKind,
    product: Option<String>,
    kwh: u64,
    shares: Vec<Share>,
    co2: Decimal,
    hydrogen: Option<BlendedHydrogen>,
}

impl LabelMix {
    /// What the mix describes.
    #[must_use]
    pub fn kind(&self) -> MixKind {
        self.kind
    }

    /// The heading: a product's name, or the German name of the kind of mix.
    #[must_use]
    pub fn name(&self) -> &str {
        self.product.as_deref().unwrap_or(self.kind.name())
    }

    /// The kWh it describes.
    #[must_use]
    pub fn kwh(&self) -> u64 {
        self.kwh
    }

    /// All six shares in the statute's order, zeros included.
    #[must_use]
    pub fn shares(&self) -> &[Share] {
        &self.shares
    }

    /// The share of one source.
    #[must_use]
    pub fn share(&self, source: Source) -> Share {
        // `show` makes one share of each source, in their order.
        self.shares[source as usize]
    }

    /// CO₂ in whole g/kWh (Abs. 3).
    #[must_use]
    pub fn co2(&self) -> Decimal {
        self.co2
    }

    /// The hydrogen blended into the gas, which must be named apart; `None` if there is none.
    #[must_use]
    pub fn hydrogen(&self) -> Option<&BlendedHydrogen> {
        self.hydrogen.as_ref()
    }

    /// The sentence that asks for the mix.
    #[must_use]
    pub fn basis(&self) -> &'static str {
        self.kind.basis()
    }
}

/// kWh in Germany that guarantees of origin cover, by source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[non_exhaustive]
pub struct Guaranteed {
    /// The source.
    pub source: Source,
    /// The kWh.
    pub kwh: u64,
}

/// A supplier's label for gas and hydrogen for a year.
///
/// It holds the figures that go to the Umweltbundesamt once a year, the quantities behind them included (§ 42d Abs. 8
/// EnWG). Printed with `{}`, it is a table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Label {
    year: u16,
    source: String,
    germany: LabelMix,
    all_states: Option<LabelMix>,
    products: Vec<LabelMix>,
    guaranteed: Vec<Guaranteed>,
    names: BTreeMap<String, usize>,
}

impl Label {
    /// The year of the deliveries.
    #[must_use]
    pub fn year(&self) -> u16 {
        self.year
    }

    /// Where the residual mix is from.
    #[must_use]
    pub fn source(&self) -> &str {
        &self.source
    }

    /// The supplier's mix in Germany (Abs. 1 Satz 2 Nr. 1).
    #[must_use]
    pub fn germany(&self) -> &LabelMix {
        &self.germany
    }

    /// The supplier's mix in all member states where it is active; `None` if that is Germany alone (Nr. 2).
    #[must_use]
    pub fn all_states(&self) -> Option<&LabelMix> {
        self.all_states.as_ref()
    }

    /// The tariffs over the year, in the order given. A bill shows [`bill`] instead.
    #[must_use]
    pub fn products(&self) -> &[LabelMix] {
        &self.products
    }

    /// One tariff over the year.
    #[must_use]
    pub fn product(&self, name: &str) -> Option<&LabelMix> {
        self.products.get(*self.names.get(name)?)
    }

    /// What guarantees of origin cover in Germany, by source: the proof the Umweltbundesamt may ask for (Abs. 5).
    #[must_use]
    pub fn guaranteed(&self) -> &[Guaranteed] {
        &self.guaranteed
    }
}

fn table(f: &mut fmt::Formatter<'_>, mixes: &[(&LabelMix, &str)]) -> fmt::Result {
    let row = |f: &mut fmt::Formatter<'_>, name: &str, cell: &dyn Fn(&LabelMix, &str) -> String| {
        write!(f, "{name:<36}")?;
        for (mix, header) in mixes {
            write!(f, "  {:>width$}", cell(mix, header), width = header.chars().count().max(7))?;
        }
        writeln!(f)
    };
    if mixes.len() > 1 {
        row(f, "", &|_, header| header.to_owned())?;
    }
    for source in Source::ALL {
        row(f, source.short(), &|mix, _| format!("{} %", mix.share(source).percent))?;
    }
    row(f, "CO₂ in g/kWh", &|mix, _| mix.co2.to_string())?;
    if mixes.iter().any(|(mix, _)| mix.hydrogen.is_some()) {
        let cell = |mix: &LabelMix, _: &str| {
            mix.hydrogen.map_or_else(|| "–".to_owned(), |hydrogen| format!("{} %", hydrogen.percent))
        };
        row(f, "Dem Gas beigemischter Wasserstoff", &cell)?;
    }
    Ok(())
}

impl fmt::Display for LabelMix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{} ({} kWh)\n", self.name(), self.kwh)?;
        table(f, &[(self, "")])
    }
}

impl fmt::Display for Label {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut mixes = vec![(&self.germany, "Deutschland")];
        mixes.extend(self.all_states.iter().map(|mix| (mix, "Alle Staaten")));
        mixes.extend(self.products.iter().map(|mix| (mix, mix.name())));
        writeln!(f, "Gas- und Wasserstoffkennzeichnung {}\n", self.year)?;
        table(f, &mixes)?;
        writeln!(f, "\nRestenergieträgermix: {}", self.source)
    }
}

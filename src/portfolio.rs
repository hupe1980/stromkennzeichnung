use std::collections::BTreeMap;

use crate::mix::{HUNDRED, Mix, Reference, Source, check_name, unscaled};
use crate::{Country, Error, Label, Place};

/// Twice what Germany uses in a year; bounds the integers used inside.
pub(crate) const MOST_KWH: u64 = 1_000_000_000_000;

/// § 42 EnWG reads as computed here since 2023-01-01.
const FIRST_YEAR: u16 = 2023;

/// Where purchased electricity is from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// Unknown: bought on the exchange, or from an own plant with the market premium. It counts as the reference
    /// year's mix of unknown origin (§ 42 Abs. 4 EnWG).
    Unknown,
    /// The mix the seller passed on, or [`Mix::of`] an own power plant.
    Mix(Mix),
}

impl From<Mix> for Origin {
    fn from(mix: Mix) -> Self {
        Self::Mix(mix)
    }
}

/// What the customers of a product, or all customers without one, used in the year, and where it was from.
///
/// Guarantees and purchases must cover the delivered kWh exactly.
///
/// ```
/// use stromkennzeichnung::{Delivery, Origin};
///
/// // 86 guarantees of 1 MWh cover 85,100 kWh; nothing is left to purchase.
/// let green = Delivery::new(85_100).guarantees("NO", 50).guarantees("AT", 36);
/// // 40 MWh are guaranteed, the origin of the other 60,300 kWh is unknown.
/// let mixed = Delivery::new(100_300).guarantees("NO", 40).remainder(Origin::Unknown);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use]
pub struct Delivery {
    pub(crate) kwh: u64,
    pub(crate) guarantees: Vec<(String, u64)>,
    /// `None` stands for the kWh nothing else covers.
    pub(crate) purchases: Vec<(Option<u64>, Origin)>,
}

impl Delivery {
    /// kWh delivered to end customers in the year. Sales to resellers do not count.
    pub fn new(kwh: u64) -> Self {
        Self { kwh, guarantees: Vec::new(), purchases: Vec::new() }
    }

    /// Guarantees of origin cancelled for this delivery: the country's code, such as `"NO"`, and MWh.
    ///
    /// As one guarantee is 1 MWh, they may exceed the delivery by less than that (§ 30 Abs. 1 HkRNDV).
    pub fn guarantees(mut self, country: impl Into<String>, mwh: u64) -> Self {
        let country = country.into();
        match self.guarantees.iter_mut().find(|(known, _)| *known == country) {
            Some((_, sum)) => *sum = sum.saturating_add(mwh),
            None => self.guarantees.push((country, mwh)),
        }
        self
    }

    /// Electricity for the kWh that no guarantee covers: a [`Mix`], or [`Origin::Unknown`].
    pub fn purchase(mut self, kwh: u64, origin: impl Into<Origin>) -> Self {
        self.purchases.push((Some(kwh), origin.into()));
        self
    }

    /// The origin of all kWh that neither a guarantee nor another purchase covers. Can be said once.
    pub fn remainder(mut self, origin: impl Into<Origin>) -> Self {
        self.purchases.push((None, origin.into()));
        self
    }

    /// kWh covered by guarantees.
    fn guaranteed(&self) -> u64 {
        let mwh = self.guarantees.iter().fold(0, |sum: u64, (_, mwh)| sum.saturating_add(*mwh));
        self.kwh.min(mwh.saturating_mul(1000))
    }

    /// kWh covered by purchases that name them.
    fn purchased(&self) -> u64 {
        self.purchases.iter().filter_map(|(kwh, _)| *kwh).fold(0, u64::saturating_add)
    }

    fn remainder_kwh(&self) -> u64 {
        self.kwh.saturating_sub(self.guaranteed()).saturating_sub(self.purchased())
    }

    fn remainders(&self) -> usize {
        self.purchases.iter().filter(|(kwh, _)| kwh.is_none()).count()
    }

    /// With the remainder as kWh, as it belongs to this delivery alone. Two of them stay, to be refused.
    fn settled(mut self) -> Self {
        if self.remainders() == 1 {
            let left = self.remainder_kwh();
            for (kwh, _) in &mut self.purchases {
                kwh.get_or_insert(left);
            }
        }
        self
    }

    fn and(self, other: Self) -> Self {
        let (mut sum, other) = (self.settled(), other.settled());
        sum.kwh = sum.kwh.saturating_add(other.kwh);
        sum.purchases.extend(other.purchases);
        other.guarantees.into_iter().fold(sum, |sum, (country, mwh)| sum.guarantees(country, mwh))
    }
}

/// Everything a supplier delivered to end customers in a year.
///
/// The total mix is the sum of the parts. It is never entered, so it cannot contradict them.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use]
pub struct Portfolio {
    pub(crate) year: u16,
    pub(crate) rest: Option<Delivery>,
    pub(crate) products: Vec<(String, Delivery)>,
    pub(crate) tenant_kwh: u64,
}

impl Portfolio {
    /// An empty portfolio of a calendar year, 2023 or later.
    pub fn new(year: u16) -> Self {
        Self { year, rest: None, products: Vec::new(), tenant_kwh: 0 }
    }

    /// What was delivered to all customers without a product of its own mix. Several deliveries add up.
    pub fn rest(mut self, delivery: Delivery) -> Self {
        self.rest = Some(match self.rest {
            Some(rest) => rest.and(delivery),
            None => delivery,
        });
        self
    }

    /// A product with its own mix, by the name customers know. Enter tariffs with the same mix as one product.
    pub fn product(mut self, name: impl Into<String>, delivery: Delivery) -> Self {
        self.products.push((name.into(), delivery));
        self
    }

    /// Tenant electricity supported under the EEG (§ 42a EnWG) in kWh. Several buildings add up.
    ///
    /// It comes on top of the deliveries: what the tenants got from the grid belongs to the rest or a product.
    pub fn tenant_kwh(mut self, kwh: u64) -> Self {
        self.tenant_kwh = self.tenant_kwh.saturating_add(kwh);
        self
    }

    /// The label for the year.
    ///
    /// # Errors
    ///
    /// Whatever does not add up, by name and amount: see [`Error`].
    pub fn label(&self, reference: &Reference) -> Result<Label, Error> {
        Label::new(self, reference)
    }

    /// The rest and the products as sums, checked.
    pub(crate) fn supplies(&self, reference: &Reference) -> Result<(Option<Supply>, Vec<Supply>), Error> {
        if self.year < FIRST_YEAR {
            return Err(Error::TooEarly { year: self.year, first: FIRST_YEAR });
        }
        if self.year != reference.year {
            return Err(Error::Year { portfolio: self.year, reference: reference.year });
        }
        let deliveries = self.rest.iter().chain(self.products.iter().map(|(_, delivery)| delivery));
        let kwh =
            deliveries.fold(u128::from(self.tenant_kwh), |sum, delivery| sum + u128::from(delivery.kwh));
        if kwh > u128::from(MOST_KWH) {
            return Err(Error::TooMuch);
        }
        if self.rest.is_none() && self.products.is_empty() {
            return Err(Error::Empty);
        }
        let rest = self.rest.as_ref().map(|delivery| Supply::new(None, delivery, reference)).transpose()?;
        let products = self.products.iter().map(|(name, delivery)| {
            check_name(name)?;
            Supply::new(Some(name), delivery, reference)
        });
        Ok((rest, products.collect::<Result<_, _>>()?))
    }
}

/// A delivery as sums, before the EEG share.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Supply {
    /// Delivered kWh, tenant electricity included.
    pub kwh: i128,
    /// kWh × share, by source; together `kwh × HUNDRED`.
    pub parts: [i128; 7],
    /// kWh × CO₂, in units of `Mix::co2`.
    pub co2: i128,
    /// kWh covered by guarantees.
    pub guaranteed: u64,
    /// kWh of unknown origin.
    pub unknown: i128,
    /// Guarantees by country.
    pub countries: BTreeMap<Country, u64>,
}

impl Supply {
    fn new(name: Option<&str>, delivery: &Delivery, reference: &Reference) -> Result<Self, Error> {
        let kwh = delivery.kwh;
        let name = || name.map_or(Place::Rest, |name| Place::Product(name.to_owned()));
        if kwh == 0 {
            return Err(Error::NothingDelivered { delivery: name() });
        }

        let guarantees = delivery.guarantees.iter().fold(0, |sum: u64, (_, mwh)| sum.saturating_add(*mwh));
        if guarantees > kwh.div_ceil(1000) {
            return Err(Error::Guarantees { delivery: name(), kwh, guarantees });
        }
        if delivery.remainders() > 1 {
            return Err(Error::Remainders { delivery: name() });
        }
        let (guaranteed, left) = (delivery.guaranteed(), delivery.remainder_kwh());
        let purchased = delivery.purchased();
        if guaranteed.saturating_add(purchased) > kwh || (left > 0 && delivery.remainders() == 0) {
            return Err(Error::Origins { delivery: name(), kwh, guaranteed, purchased });
        }

        let mut supply = Self { kwh: kwh.into(), guaranteed, ..Self::default() };
        for (code, mwh) in &delivery.guarantees {
            let country =
                code.parse().map_err(|_| Error::GuaranteeCountry { delivery: name(), code: code.clone() })?;
            if *mwh > 0 {
                *supply.countries.entry(country).or_default() += mwh;
            }
        }
        let renewable = Source::Renewable as usize;
        supply.parts[renewable] = i128::from(guaranteed) * HUNDRED;
        // A seller passes on whole percentages, so the unknown mix's share may arrive rounded up.
        let most = unknown_renewables(&reference.unknown);
        for (kwh, origin) in &delivery.purchases {
            let kwh = i128::from(kwh.unwrap_or(left));
            let mix = match origin {
                Origin::Unknown => {
                    supply.unknown += kwh;
                    &reference.unknown
                }
                Origin::Mix(mix) => {
                    if let Some(source) = mix.supported() {
                        return Err(Error::Purchase { delivery: name(), source: source.key() });
                    }
                    if mix.shares[renewable] > most {
                        let share = unscaled(mix.shares[renewable]);
                        return Err(Error::Renewables { delivery: name(), share, most: unscaled(most) });
                    }
                    mix
                }
            };
            for (part, share) in supply.parts.iter_mut().zip(mix.shares) {
                *part += kwh * share;
            }
            supply.co2 += kwh * mix.co2;
        }
        Ok(supply)
    }

    pub fn add(&mut self, other: &Self) {
        self.kwh += other.kwh;
        for (part, more) in self.parts.iter_mut().zip(other.parts) {
            *part += more;
        }
        self.co2 += other.co2;
        self.guaranteed += other.guaranteed;
        self.unknown += other.unknown;
        for (country, mwh) in &other.countries {
            *self.countries.entry(*country).or_default() += mwh;
        }
    }

    pub fn add_tenants(&mut self, kwh: u64) {
        self.kwh += i128::from(kwh);
        self.parts[Source::TenantEeg as usize] += i128::from(kwh) * HUNDRED;
    }
}

/// The unknown mix's share of renewables, rounded up to whole percent.
fn unknown_renewables(unknown: &Mix) -> i128 {
    let one = HUNDRED / 100;
    (unknown.shares[Source::Renewable as usize] + one - 1) / one * one
}

use std::collections::BTreeMap;
use std::fmt;

use rust_decimal::Decimal;

use crate::mix::{HUNDRED, Mix, Reference, Source};
use crate::portfolio::{Portfolio, Supply};
use crate::round::{close, decimal, percent, round, shown};
use crate::{Country, Error};

const EEG: usize = Source::Eeg as usize;
const TENANT: usize = Source::TenantEeg as usize;

/// What a mix describes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize), serde(rename_all = "snake_case"))]
pub enum MixKind {
    /// Everything the supplier delivered, without the EEG-supported share.
    Total,
    /// Everything the supplier delivered, with it; only where no product differs.
    Sales,
    /// One product.
    Product,
    /// What is left when all products are taken out.
    Remaining,
    /// One building with tenant electricity.
    Tenants,
    /// The average of the generation in Germany.
    German,
    /// The mix that electricity of unknown origin was counted with.
    Unknown,
}

impl MixKind {
    /// The German name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Total => "Gesamtenergieträgermix",
            Self::Sales => "Unternehmensverkaufsmix",
            Self::Product => "Produktmix",
            Self::Remaining => "Verbleibender Energieträgermix",
            Self::Tenants => "Mieterstrommix",
            Self::German => "Stromerzeugung in Deutschland",
            Self::Unknown => "Strom unbekannter Herkunft",
        }
    }

    /// The paragraph that asks for it, and the guide where only the guide says how.
    #[must_use]
    pub const fn basis(self) -> &'static str {
        match self {
            Self::Total => "§ 42 Abs. 1 Nr. 1 EnWG",
            Self::Sales => "§ 42 Abs. 3 Satz 2 EnWG",
            Self::Product | Self::Remaining => "§ 42 Abs. 3 Satz 1 EnWG",
            Self::Tenants => "§ 42a Abs. 5 EnWG; BDEW-Leitfaden 8.10",
            Self::German => "§ 42 Abs. 2 EnWG",
            Self::Unknown => "§ 42 Abs. 4 Satz 3 EnWG",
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

/// A country's share of the cancelled guarantees of origin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[non_exhaustive]
pub struct CountryShare {
    /// The country.
    pub country: Country,
    /// What the label shows, in % with one decimal. The countries of a mix add up to exactly 100.
    pub percent: Decimal,
}

/// One mix of a label, ready to print.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LabelMix {
    kind: MixKind,
    product: Option<String>,
    kwh: Option<u64>,
    shares: Vec<Share>,
    co2: Decimal,
    waste: Decimal,
    countries: Vec<CountryShare>,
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
        match (self.kind, &self.product) {
            (MixKind::Product, Some(product)) => product,
            _ => self.kind.name(),
        }
    }

    /// The product it describes, or that a building is supplied from.
    #[must_use]
    pub fn product(&self) -> Option<&str> {
        self.product.as_deref()
    }

    /// The kWh it describes; `None` for the German average.
    #[must_use]
    pub fn kwh(&self) -> Option<u64> {
        self.kwh
    }

    /// The shares in the statute's order.
    ///
    /// Sources with 0 % are there too, except those the mix cannot have: EEG-supported electricity in the total
    /// mix, and tenant electricity where there is none.
    #[must_use]
    pub fn shares(&self) -> &[Share] {
        &self.shares
    }

    /// The share of one source, if the mix can have it.
    #[must_use]
    pub fn share(&self, source: Source) -> Option<&Share> {
        self.shares.iter().find(|share| share.source == source)
    }

    /// CO₂ in whole g/kWh.
    #[must_use]
    pub fn co2(&self) -> Decimal {
        self.co2
    }

    /// Radioactive waste in g/kWh, four decimals.
    #[must_use]
    pub fn waste(&self) -> Decimal {
        self.waste
    }

    /// The countries of the cancelled guarantees of origin, by code. Must be printed (§ 42 Abs. 1 Nr. 3 EnWG).
    #[must_use]
    pub fn countries(&self) -> &[CountryShare] {
        &self.countries
    }

    /// The paragraph that asks for the mix.
    #[must_use]
    pub fn basis(&self) -> &'static str {
        self.kind.basis()
    }
}

/// The three figures for the register of guarantees of origin at the UBA, due by 1 July (§ 30 Abs. 5 HkRNDV).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[non_exhaustive]
pub struct Register {
    /// The year of the deliveries.
    pub year: u16,
    /// Renewables with guarantees of origin in the total mix as the label shows them, in %. Includes those in
    /// electricity of unknown origin.
    pub renewable_percent: Decimal,
    /// kWh delivered to end customers, tenant electricity included.
    pub delivered_kwh: u64,
    /// kWh of renewables with cancelled guarantees, before the EEG share is taken off. Without those in
    /// electricity of unknown origin.
    pub guaranteed_kwh: u64,
}

/// A mix as fractions: `parts` of `whole`, and CO₂ as `co2 / co2_whole` g/kWh.
struct Fractions {
    kind: MixKind,
    kwh: Option<i128>,
    parts: [i128; 7],
    whole: i128,
    co2: i128,
    co2_whole: i128,
}

/// Units of `Mix::co2` in a gram.
const GRAM: i128 = 10_000;

impl Fractions {
    fn total(supply: &Supply) -> Self {
        Self {
            kind: MixKind::Total,
            kwh: Some(supply.kwh),
            parts: supply.parts,
            whole: supply.kwh * HUNDRED,
            co2: supply.co2,
            co2_whole: supply.kwh * GRAM,
        }
    }

    /// With the EEG share, which takes its part of every source but tenant electricity (§ 42 Abs. 3a, § 42a Abs. 5).
    fn with_eeg(kind: MixKind, supply: &Supply, eeg: i128) -> Self {
        let mut parts = supply.parts.map(|part| part * (HUNDRED - eeg));
        parts[TENANT] = supply.parts[TENANT] * HUNDRED;
        parts[EEG] = (supply.kwh * HUNDRED - supply.parts[TENANT]) * eeg;
        Self {
            kind,
            kwh: Some(supply.kwh),
            parts,
            whole: supply.kwh * HUNDRED * HUNDRED,
            co2: supply.co2 * (HUNDRED - eeg),
            co2_whole: supply.kwh * GRAM * HUNDRED,
        }
    }

    /// A published mix, as it is.
    fn published(kind: MixKind, mix: &Mix, kwh: Option<i128>) -> Self {
        Self { kind, kwh, parts: mix.shares, whole: HUNDRED, co2: mix.co2, co2_whole: GRAM }
    }

    /// `rest_kwh` of this mix and `tenant_kwh` of tenant electricity.
    fn with_tenants(self, tenant_kwh: i128, rest_kwh: i128) -> Self {
        let kwh = tenant_kwh + rest_kwh;
        let mut parts = self.parts.map(|part| part * rest_kwh);
        parts[TENANT] = self.whole * tenant_kwh;
        Self {
            kind: MixKind::Tenants,
            kwh: Some(kwh),
            parts,
            whole: self.whole * kwh,
            co2: self.co2 * rest_kwh,
            co2_whole: self.co2_whole * kwh,
        }
    }

    /// The shares as commercial rounding gives them; they may miss 100 %.
    fn rounded(&self) -> [i128; 7] {
        self.parts.map(|part| shown(part, self.whole))
    }

    fn show(&self, product: Option<&str>, countries: &BTreeMap<Country, u64>) -> LabelMix {
        let closed = close(&self.parts, self.whole, Some(EEG));
        let absent = |i| self.parts[i] == 0 && (i == TENANT || i == EEG);
        let shares = Source::ALL.into_iter().zip(closed).filter(|&(source, _)| !absent(source as usize));
        let share = |(source, tenths)| Share {
            source,
            percent: percent(tenths),
            exact: decimal(round(self.parts[source as usize], self.whole, 28), 26).normalize(),
        };

        let mwh: Vec<i128> = countries.values().map(|&mwh| mwh.into()).collect();
        let closed = if mwh.is_empty() { Vec::new() } else { close(&mwh, mwh.iter().sum(), None) };
        let country = |(&country, tenths)| CountryShare { country, percent: percent(tenths) };

        LabelMix {
            kind: self.kind,
            product: product.map(str::to_owned),
            kwh: self.kwh.map(whole_kwh),
            shares: shares.map(share).collect(),
            co2: decimal(round(self.co2, self.co2_whole, 0), 0),
            // 0.0027 g per kWh of nuclear electricity (BDEW guide 6.10.5), in units of 0.0001 g.
            waste: decimal(round(self.parts[Source::Nuclear as usize] * 27, self.whole, 0), 4),
            countries: countries.keys().zip(closed).map(country).collect(),
        }
    }
}

fn whole_kwh(kwh: i128) -> u64 {
    u64::try_from(kwh).unwrap_or(u64::MAX)
}

/// A supplier's electricity label for a year: every mix, computed and rounded once.
///
/// Printed with `{}`, it is a table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Label {
    year: u16,
    source: String,
    total: LabelMix,
    sales: Option<LabelMix>,
    products: Vec<LabelMix>,
    remaining: Option<LabelMix>,
    german: LabelMix,
    unknown: Option<LabelMix>,
    register: Register,
    /// Position of each product, also where none differs.
    names: BTreeMap<String, usize>,
    /// What a building can be supplied from: the products, empty if none differs.
    supplies: Vec<Supply>,
    /// And what everyone else gets: everything if none differs.
    rest: Option<Supply>,
    eeg: i128,
    tenant_kwh: u64,
}

impl Label {
    pub(crate) fn new(portfolio: &Portfolio, reference: &Reference) -> Result<Self, Error> {
        let (mut rest, mut supplies) = portfolio.supplies(reference)?;
        let mut names = BTreeMap::new();
        for (i, (name, _)) in portfolio.products.iter().enumerate() {
            if names.insert(name.clone(), i).is_some() {
                return Err(Error::ProductTwice(name.clone()));
            }
        }

        let mut all = Supply::default();
        for supply in rest.iter().chain(&supplies) {
            all.add(supply);
        }
        let eeg = reference.german.shares[EEG];
        let with_eeg = |kind, supply: &Supply| Fractions::with_eeg(kind, supply, eeg);
        // Products are one if their shares do not differ on the label (guide 4.1.2): compared as commercially rounded,
        // since the unit that closes a sum to 100 % may go to different sources in nearly equal mixes.
        let mut each =
            rest.iter().chain(&supplies).map(|supply| with_eeg(MixKind::Product, supply).rounded());
        let first = each.next();
        let differ = each.any(|other| Some(other) != first);
        if !differ {
            (rest, supplies) = (Some(all.clone()), Vec::new());
        }
        let remaining = rest.as_ref().filter(|_| differ);
        let remaining =
            remaining.map(|supply| with_eeg(MixKind::Remaining, supply).show(None, &supply.countries));
        let products = supplies.iter().zip(&portfolio.products).map(|(supply, (name, _))| {
            with_eeg(MixKind::Product, supply).show(Some(name), &supply.countries)
        });
        let products = products.collect();

        all.add_tenants(portfolio.tenant_kwh);
        let none = BTreeMap::new();
        let total = Fractions::total(&all).show(None, &all.countries);
        let unknown = Fractions::published(MixKind::Unknown, &reference.unknown, Some(all.unknown));
        Ok(Self {
            year: portfolio.year,
            source: reference.source.clone(),
            sales: (!differ).then(|| with_eeg(MixKind::Sales, &all).show(None, &all.countries)),
            products,
            remaining,
            german: Fractions::published(MixKind::German, &reference.german, None).show(None, &none),
            unknown: (all.unknown > 0).then(|| unknown.show(None, &none)),
            register: Register {
                year: portfolio.year,
                renewable_percent: total.share(Source::Renewable).map(|s| s.percent).unwrap_or_default(),
                delivered_kwh: whole_kwh(all.kwh),
                guaranteed_kwh: all.guaranteed,
            },
            total,
            names,
            supplies,
            rest,
            eeg,
            tenant_kwh: portfolio.tenant_kwh,
        })
    }

    /// The year of the deliveries.
    #[must_use]
    pub fn year(&self) -> u16 {
        self.year
    }

    /// Where the reference figures are from.
    #[must_use]
    pub fn source(&self) -> &str {
        &self.source
    }

    /// Everything delivered, without the EEG-supported share (§ 42 Abs. 1 Nr. 1 EnWG).
    #[must_use]
    pub fn total(&self) -> &LabelMix {
        &self.total
    }

    /// Everything delivered, with the EEG-supported share; `None` if products differ (§ 42 Abs. 3 Satz 2 EnWG).
    #[must_use]
    pub fn sales(&self) -> Option<&LabelMix> {
        self.sales.as_ref()
    }

    /// The products in the order given; empty if none differs.
    #[must_use]
    pub fn products(&self) -> &[LabelMix] {
        &self.products
    }

    /// One product, if products differ.
    #[must_use]
    pub fn product(&self, name: &str) -> Option<&LabelMix> {
        self.products.get(*self.names.get(name)?)
    }

    /// What is left when all products are taken out; `None` if none differs or nothing is left.
    #[must_use]
    pub fn remaining(&self) -> Option<&LabelMix> {
        self.remaining.as_ref()
    }

    /// The average of the generation in Germany (§ 42 Abs. 2 EnWG).
    #[must_use]
    pub fn german(&self) -> &LabelMix {
        &self.german
    }

    /// The mix that electricity of unknown origin was counted with, and its kWh; `None` if there was none.
    ///
    /// Customers must be told what it is made of (§ 42 Abs. 4 Satz 3 EnWG).
    #[must_use]
    pub fn unknown(&self) -> Option<&LabelMix> {
        self.unknown.as_ref()
    }

    /// The figures for the register of guarantees of origin.
    #[must_use]
    pub fn register(&self) -> &Register {
        &self.register
    }

    /// The mixes a customer's bill shows, in order (BDEW guide 4.1).
    ///
    /// `products` are those the customer bought in the billing period: none, one, or several after a change. The mix of
    /// unknown origin comes last, if there was any. The bill of a tenant with tenant electricity shows
    /// [`Self::total`], [`Self::tenants`], [`Self::german`] and [`Self::unknown`] instead.
    ///
    /// # Errors
    ///
    /// A product the label does not have. If it did not exist in the label's year, bill as if none was bought
    /// and say why (guide 4.4.1).
    pub fn bill(&self, products: &[&str]) -> Result<Vec<&LabelMix>, Error> {
        let mut mixes = Vec::with_capacity(products.len() + 4);
        mixes.push(&self.total);
        for (i, name) in products.iter().enumerate() {
            let position = *self.names.get(*name).ok_or_else(|| Error::NoProduct((*name).to_owned()))?;
            if !products[..i].contains(name) {
                mixes.extend(self.products.get(position));
            }
        }
        mixes.extend(&self.sales);
        mixes.extend(&self.remaining);
        mixes.push(&self.german);
        mixes.extend(&self.unknown);
        Ok(mixes)
    }

    /// The mix of a building with tenant electricity (§ 42a Abs. 5 EnWG), the same for all its tenants.
    ///
    /// `tenant_kwh` is the building's tenant electricity, `rest_kwh` what its tenants got from the grid, and
    /// `product` what they got it from: `None` for no product.
    ///
    /// # Errors
    ///
    /// More tenant or grid electricity than the portfolio has, no electricity at all, an unknown product, or `None`
    /// where every customer has a product.
    pub fn tenants(&self, product: Option<&str>, tenant_kwh: u64, rest_kwh: u64) -> Result<LabelMix, Error> {
        let supply = match product {
            Some(name) => {
                let position = *self.names.get(name).ok_or_else(|| Error::NoProduct(name.to_owned()))?;
                self.supplies.get(position)
            }
            None => None,
        };
        let supply = supply.or(self.rest.as_ref()).ok_or(Error::NoRest)?;
        if tenant_kwh > self.tenant_kwh || (tenant_kwh == 0 && rest_kwh == 0) {
            return Err(Error::Tenants { tenant_kwh, portfolio: self.tenant_kwh });
        }
        let delivered = whole_kwh(supply.kwh);
        if rest_kwh > delivered {
            return Err(Error::Grid { rest_kwh, delivered });
        }
        let mix = Fractions::with_eeg(MixKind::Tenants, supply, self.eeg)
            .with_tenants(tenant_kwh.into(), rest_kwh.into());
        let none = BTreeMap::new();
        let countries = if rest_kwh > 0 { &supply.countries } else { &none };
        Ok(mix.show(product, countries))
    }
}

/// A source's name, short enough for a table of 80 columns.
fn short(source: Source) -> &'static str {
    match source {
        Source::TenantEeg => "Mieterstrom, EEG-gefördert",
        Source::Renewable => "Erneuerbare mit Herkunftsnachweis",
        Source::Eeg => "Erneuerbare, EEG-gefördert",
        other => other.name(),
    }
}

impl fmt::Display for Label {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut mixes = vec![(&self.total, "Gesamt")];
        mixes.extend(self.sales.iter().map(|mix| (mix, "Unternehmen")));
        mixes.extend(self.products.iter().map(|mix| (mix, mix.name())));
        mixes.extend(self.remaining.iter().map(|mix| (mix, "Verbleibend")));
        mixes.push((&self.german, "Deutschland"));
        mixes.extend(self.unknown.iter().map(|mix| (mix, "Unbekannt")));

        let row = |f: &mut fmt::Formatter<'_>, name: &str, cell: &dyn Fn(&LabelMix, &str) -> String| {
            write!(f, "{name:<33}")?;
            for (mix, header) in &mixes {
                write!(f, "  {:>width$}", cell(mix, header), width = header.chars().count().max(7))?;
            }
            writeln!(f)
        };
        writeln!(f, "Stromkennzeichnung {}\n", self.year)?;
        row(f, "", &|_, header| header.to_owned())?;
        for source in Source::ALL {
            if mixes.iter().any(|(mix, _)| mix.share(source).is_some()) {
                row(f, short(source), &|mix, _| {
                    mix.share(source).map_or_else(|| "–".to_owned(), |share| format!("{} %", share.percent))
                })?;
            }
        }
        row(f, "CO₂ in g/kWh", &|mix, _| mix.co2.to_string())?;
        row(f, "Radioaktiver Abfall in g/kWh", &|mix, _| mix.waste.to_string())?;

        writeln!(f)?;
        for (mix, header) in &mixes {
            if !mix.countries.is_empty() {
                write!(f, "Herkunftsnachweise {header}:")?;
                for (i, share) in mix.countries.iter().enumerate() {
                    write!(f, "{} {} {} %", if i == 0 { "" } else { "," }, share.country, share.percent)?;
                }
                writeln!(f)?;
            }
        }
        if let Some(mix) = &self.unknown {
            writeln!(f, "{}: {} kWh", mix.name(), mix.kwh.unwrap_or_default())?;
        }
        writeln!(f, "Bezugsgrößen: {}", self.source)
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for LabelMix {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut out = serializer.serialize_struct("LabelMix", 9)?;
        out.serialize_field("kind", &self.kind)?;
        out.serialize_field("name", self.name())?;
        out.serialize_field("product", &self.product)?;
        out.serialize_field("kwh", &self.kwh)?;
        out.serialize_field("shares", &self.shares)?;
        out.serialize_field("co2", &self.co2)?;
        out.serialize_field("waste", &self.waste)?;
        out.serialize_field("countries", &self.countries)?;
        out.serialize_field("basis", self.basis())?;
        out.end()
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Label {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut out = serializer.serialize_struct("Label", 9)?;
        out.serialize_field("year", &self.year)?;
        out.serialize_field("source", &self.source)?;
        out.serialize_field("total", &self.total)?;
        out.serialize_field("sales", &self.sales)?;
        out.serialize_field("products", &self.products)?;
        out.serialize_field("remaining", &self.remaining)?;
        out.serialize_field("german", &self.german)?;
        out.serialize_field("unknown", &self.unknown)?;
        out.serialize_field("register", &self.register)?;
        out.end()
    }
}

use std::fmt;
use std::str::FromStr;

use rust_decimal::Decimal;

use crate::Error;

/// Decimals an input may have.
pub(crate) const DECIMALS: u32 = 4;
/// 100 % in the integers used inside: 1/10,000 %.
pub(crate) const HUNDRED: i128 = 1_000_000;

/// An energy source of § 42 Abs. 1 Nr. 1 and Abs. 3 EnWG, in the statute's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "snake_case"))]
pub enum Source {
    /// Kernkraft
    Nuclear,
    /// Kohle
    Coal,
    /// Erdgas
    NaturalGas,
    /// Sonstige fossile Energieträger
    OtherFossil,
    /// Mieterstrom, gefördert nach dem EEG
    TenantEeg,
    /// Erneuerbare Energien mit Herkunftsnachweis, nicht gefördert nach dem EEG
    Renewable,
    /// Erneuerbare Energien, gefördert nach dem EEG
    Eeg,
}

impl Source {
    /// All sources, in the order of a label.
    pub const ALL: [Self; 7] = [
        Self::Nuclear,
        Self::Coal,
        Self::NaturalGas,
        Self::OtherFossil,
        Self::TenantEeg,
        Self::Renewable,
        Self::Eeg,
    ];

    /// The name in JSON and in error messages.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Nuclear => "nuclear",
            Self::Coal => "coal",
            Self::NaturalGas => "natural_gas",
            Self::OtherFossil => "other_fossil",
            Self::TenantEeg => "tenant_eeg",
            Self::Renewable => "renewable",
            Self::Eeg => "eeg",
        }
    }

    /// The statute's name, as a label prints it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Nuclear => "Kernkraft",
            Self::Coal => "Kohle",
            Self::NaturalGas => "Erdgas",
            Self::OtherFossil => "Sonstige fossile Energieträger",
            Self::TenantEeg => "Mieterstrom, gefördert nach dem EEG",
            Self::Renewable => "Erneuerbare Energien mit Herkunftsnachweis, nicht gefördert nach dem EEG",
            Self::Eeg => "Erneuerbare Energien, gefördert nach dem EEG",
        }
    }
}

/// The country a guarantee of origin comes from: two capital letters (ISO 3166-1 alpha-2), such as `NO`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Country([u8; 2]);

impl Country {
    /// The two letters.
    #[must_use]
    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.0).unwrap_or_default()
    }
}

impl FromStr for Country {
    type Err = Error;

    fn from_str(code: &str) -> Result<Self, Error> {
        match *code.as_bytes() {
            [a @ b'A'..=b'Z', b @ b'A'..=b'Z'] => Ok(Self([a, b])),
            _ => Err(Error::Country(code.to_owned())),
        }
    }
}

impl fmt::Display for Country {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.as_str())
    }
}

impl fmt::Debug for Country {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// An energy mix with its CO₂: what a supplier passes on, or what the BDEW publishes for a year.
///
/// The shares add up to exactly 100 %; the CO₂ belongs to a kWh of the whole mix.
///
/// ```
/// use rust_decimal_macros::dec;
/// use stromkennzeichnung::{Error, Mix, Source::{Coal, NaturalGas}};
///
/// let mix = Mix::new([(Coal, dec!(60)), (NaturalGas, dec!(40))], dec!(640))?;
/// assert_eq!(mix.share(Coal), dec!(60));
///
/// let wrong = Mix::new([(Coal, dec!(60)), (NaturalGas, dec!(39.9))], dec!(640));
/// assert_eq!(wrong.unwrap_err().to_string(), "the shares of a mix add up to 99.9 %, not 100 %");
/// # Ok::<(), Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mix {
    pub(crate) shares: [i128; 7],
    pub(crate) co2: i128,
}

impl Mix {
    /// A mix from shares in % and CO₂ in g/kWh. Sources left out have 0 %.
    ///
    /// # Errors
    ///
    /// Shares that do not add up to 100 %, a source named twice, and figures that are negative, too large or
    /// have more than four decimals.
    pub fn new(
        shares: impl IntoIterator<Item = (Source, Decimal)>,
        co2_g_per_kwh: Decimal,
    ) -> Result<Self, Error> {
        let mut seen = [false; 7];
        let mut all = [0; 7];
        for (source, share) in shares {
            let i = source as usize;
            if std::mem::replace(&mut seen[i], true) {
                return Err(Error::SourceTwice(source.key()));
            }
            all[i] = scaled(share, DECIMALS, HUNDRED).ok_or(Error::Share { share, decimals: DECIMALS })?;
        }
        let sum: i128 = all.iter().sum();
        if sum != HUNDRED {
            return Err(Error::Sum(unscaled(sum)));
        }
        let co2 = scaled(co2_g_per_kwh, DECIMALS, 100 * HUNDRED)
            .ok_or(Error::Co2 { co2: co2_g_per_kwh, decimals: DECIMALS })?;
        Ok(Self { shares: all, co2 })
    }

    /// Electricity from one source, for example from an own power plant.
    ///
    /// # Errors
    ///
    /// A CO₂ figure that is negative, above 10,000 g/kWh or has more than four decimals.
    pub fn of(source: Source, co2_g_per_kwh: Decimal) -> Result<Self, Error> {
        Self::new([(source, Decimal::ONE_HUNDRED)], co2_g_per_kwh)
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

    /// EEG-supported or tenant electricity, which nobody can sell on.
    pub(crate) fn supported(&self) -> Option<Source> {
        [Source::Eeg, Source::TenantEeg].into_iter().find(|&source| self.shares[source as usize] != 0)
    }
}

/// The figures of a year that every supplier needs.
///
/// The BDEW publishes both every April: the German average openly, the mix of unknown origin ("ENTSO-E-Mix,
/// bereinigt") on its data platform for registered suppliers.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Reference {
    pub(crate) year: u16,
    pub(crate) source: String,
    pub(crate) german: Mix,
    pub(crate) unknown: Mix,
}

impl Reference {
    /// `german` is the average of the generation in Germany (§ 42 Abs. 2 EnWG). Its EEG-supported share is the
    /// one every customer gets (Abs. 3a). `unknown` stands for electricity of unknown origin (Abs. 4).
    /// `source` says where the figures are from; the label repeats it.
    ///
    /// # Errors
    ///
    /// A German average without an EEG-supported share, a mix of unknown origin with EEG-supported or tenant
    /// electricity, and a source that is empty or holds control characters.
    pub fn new(year: u16, source: impl Into<String>, german: Mix, unknown: Mix) -> Result<Self, Error> {
        let source = source.into();
        check_name(&source)?;
        let eeg = german.shares[Source::Eeg as usize];
        if eeg == 0 || eeg == HUNDRED {
            return Err(Error::EegShare(unscaled(eeg)));
        }
        if let Some(source) = unknown.supported() {
            return Err(Error::Unknown(source.key()));
        }
        Ok(Self { year, source, german, unknown })
    }

    /// The year.
    #[must_use]
    pub fn year(&self) -> u16 {
        self.year
    }

    /// Where the figures are from.
    #[must_use]
    pub fn source(&self) -> &str {
        &self.source
    }

    /// The average of the generation in Germany.
    #[must_use]
    pub fn german(&self) -> &Mix {
        &self.german
    }

    /// The mix of electricity of unknown origin.
    #[must_use]
    pub fn unknown(&self) -> &Mix {
        &self.unknown
    }
}

pub(crate) fn check_name(name: &str) -> Result<(), Error> {
    if name.trim().is_empty() || name.chars().any(char::is_control) {
        return Err(Error::Name(name.to_owned()));
    }
    Ok(())
}

/// A figure as an integer with that many decimals, from 0 to `most`.
pub(crate) fn scaled(value: Decimal, decimals: u32, most: i128) -> Option<i128> {
    let n = value.normalize();
    let up = 10_i128.pow(decimals.checked_sub(n.scale())?);
    n.mantissa().checked_mul(up).filter(|scaled| (0..=most).contains(scaled))
}

pub(crate) fn unscaled(value: i128) -> Decimal {
    Decimal::try_from_i128_with_scale(value, DECIMALS).unwrap_or_default().normalize()
}

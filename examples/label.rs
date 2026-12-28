//! A supplier's label for 2025, as a table: `cargo run --example label`.

use rust_decimal_macros::dec;
use stromkennzeichnung::Source::*;
use stromkennzeichnung::{Delivery, Error, Mix, Origin, Portfolio, Reference};

fn main() -> Result<(), Error> {
    // Published every April: the BDEW's average for Germany, and its mix of unknown origin (example values here).
    let german = [
        (Coal, dec!(22.3)),
        (NaturalGas, dec!(14.7)),
        (OtherFossil, dec!(1.4)),
        (Renewable, dec!(10.7)),
        (Eeg, dec!(50.9)),
    ];
    let unknown = [
        (Nuclear, dec!(3.7)),
        (Coal, dec!(64.4)),
        (NaturalGas, dec!(27.4)),
        (OtherFossil, dec!(2.7)),
        (Renewable, dec!(1.8)),
    ];
    let reference = Reference::new(
        2025,
        "BDEW, 13.04.2026 (Deutschland); Beispielwerte (unbekannte Herkunft)",
        Mix::new(german, dec!(300))?,
        Mix::new(unknown, dec!(775))?,
    )?;

    // An upstream supplier's mix, as it passed it on.
    let upstream = Mix::new([(Coal, dec!(35)), (NaturalGas, dec!(65))], dec!(560))?;
    let label = Portfolio::new(2025)
        .rest(Delivery::new(60_000_000).purchase(20_000_000, upstream).purchase(40_000_000, Origin::Unknown))
        .product("Ökostrom", Delivery::new(39_999_100).guarantees("NO", 30_000).guarantees("AT", 10_000))
        .tenant_kwh(120_000)
        .label(&reference)?;
    println!("{label}");

    let register = label.register();
    println!("Meldung an das Herkunftsnachweisregister (§ 30 Abs. 5 HkRNDV):");
    println!("  Erneuerbare im Gesamtmix:         {} %", register.renewable_percent);
    println!("  Geliefert:                        {} kWh", register.delivered_kwh);
    println!("  Davon mit Herkunftsnachweisen:    {} kWh", register.guaranteed_kwh);
    Ok(())
}

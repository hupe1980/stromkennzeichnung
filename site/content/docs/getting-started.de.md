+++
title = "Erste Schritte"
description = "Mit einem Befehl und einer Datei zur gedruckten Kennzeichnung, danach dasselbe in Rust."
slug = "erste-schritte"
weight = 10

[extra]
search_title = "Stromkennzeichnung berechnen: erste Schritte"
+++

Neu im Thema? [Die Stromkennzeichnung erklärt](@/docs/label.de.md) sagt, wozu die Werte dienen.

## Aus einer Datei {#file}

Mit [uv](https://docs.astral.sh/uv/) ist nichts zu installieren:

```sh
uvx stromkennzeichnung --example case.json
uvx stromkennzeichnung case.json
```

Der erste Befehl schreibt einen vollständigen Fall: die veröffentlichten Werte des Jahres, einen Lieferanten mit einem
Produkt, Einkäufe bei einem Vorlieferanten und Mieterstrom. Ersetzen Sie die Werte durch Ihre;
[Die Daten](@/docs/data.de.md) sagen, woher Sie sie bekommen. Der zweite gibt die Kennzeichnung als Tabelle aus, mit
`--json` als JSON.

Geht etwas nicht auf, gibt es keine Kennzeichnung, sondern eine Meldung, die Lieferung und Menge nennt (auf Englisch).

## In Rust {#rust}

```sh
cargo add stromkennzeichnung
cargo add rust_decimal rust_decimal_macros   # für dec!(…)
```

```rust
use rust_decimal_macros::dec;
use stromkennzeichnung::Source::*;
use stromkennzeichnung::{Delivery, Error, Mix, Origin, Portfolio, Reference};

fn main() -> Result<(), Error> {
    // Die veröffentlichten Werte des Jahres. Der Mix unbekannter Herkunft enthält hier Beispielwerte.
    let german = Mix::new(
        [
            (Coal, dec!(22.3)),
            (NaturalGas, dec!(14.7)),
            (OtherFossil, dec!(1.4)),
            (Renewable, dec!(10.7)),
            (Eeg, dec!(50.9)),
        ],
        dec!(300), // g CO₂/kWh
    )?;
    let unknown = Mix::new(
        [
            (Nuclear, dec!(3.7)),
            (Coal, dec!(64.4)),
            (NaturalGas, dec!(27.4)),
            (OtherFossil, dec!(2.7)),
            (Renewable, dec!(1.8)),
        ],
        dec!(775),
    )?;
    let reference = Reference::new(2025, "BDEW, 13.04.2026", german, unknown)?;

    // Der Mix, den ein Vorlieferant weitergegeben hat, und die Lieferungen.
    let upstream = Mix::new([(Coal, dec!(35)), (NaturalGas, dec!(65))], dec!(560))?;
    let label = Portfolio::new(2025)
        .rest(Delivery::new(60_000_000).purchase(20_000_000, upstream).remainder(Origin::Unknown))
        .product("Ökostrom", Delivery::new(39_999_100).guarantees("NO", 30_000).guarantees("AT", 10_000))
        .tenant_kwh(120_000)
        .label(&reference)?;

    // Was die Rechnung eines Kunden mit diesem Produkt zeigen muss.
    for mix in label.bill(&["Ökostrom"])? {
        println!("{}: {} g CO₂/kWh, {} g/kWh", mix.name(), mix.co2(), mix.waste());
        for share in mix.shares() {
            println!("  {}: {} %", share.source.name(), share.percent);
        }
        for share in mix.countries() {
            println!("  {}: {} %", share.country, share.percent);
        }
    }

    // Ein Gebäude mit 40.000 kWh vom Dach und 60.000 kWh aus dem Netz.
    let tenants = label.tenants(None, 40_000, 60_000)?;
    assert_eq!(tenants.share(TenantEeg).unwrap().percent, dec!(40.0));

    // Womit der Strom unbekannter Herkunft gerechnet wurde.
    let unknown = label.unknown().unwrap();
    assert_eq!((unknown.kwh(), unknown.co2()), (Some(40_000_000), dec!(775)));

    // Die Werte für das Herkunftsnachweisregister.
    assert_eq!(label.register().guaranteed_kwh, 39_999_100);
    Ok(())
}
```

`println!("{label}")` gibt dieselbe Tabelle aus wie der Befehl. Für Python siehe [Python](@/docs/python.de.md).

## Eine Kennzeichnung darstellen {#showing}

- Drucken Sie jeden Mix, den `bill` liefert, mit Jahr, CO₂, Abfall und Herkunftsländern. Das Gesetz verlangt außerdem
  Ihren Namen und Ihre Kontaktdaten.
- `share.percent` ist der Wert zum Drucken: Diese Anteile ergeben genau 100. `share.source.name()` liefert den Namen, den
  das Gesetz dem Energieträger gibt.
- Produktnamen und die Quelle der Werte kommen so zurück, wie Sie sie eingegeben haben. Maskieren Sie sie, bevor Sie sie
  in HTML einsetzen.
- Berechnen Sie die Kennzeichnung einmal im Jahr und bewahren Sie sie auf. `bill` schlägt nur fertige Mixe nach.
- Der Mix unbekannter Herkunft kommt zuletzt ([warum](@/docs/rules.de.md#unknown)). Auf der Rechnung eines Mieters mit
  Mieterstrom ergänzen Sie `label.unknown()` selbst.

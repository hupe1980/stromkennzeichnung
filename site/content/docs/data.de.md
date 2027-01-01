+++
title = "Die Daten"
description = "Woher Sie jede Eingabe für die Stromkennzeichnung bekommen, wie ein Fall als JSON aussieht und was abgelehnt wird."
slug = "daten"
weight = 20

[extra]
search_title = "Daten für die Stromkennzeichnung: Quellen und JSON-Format"
+++

## Woher sie kommen {#sources}

| Eingabe | Woher |
|---|---|
| Stromerzeugung in Deutschland mit CO₂ | Der BDEW veröffentlicht sie jeden April |
| Mix unbekannter Herkunft mit CO₂ | Datenplattform des BDEW, für registrierte Lieferanten („ENTSO-E-Mix, bereinigt“) |
| Gelieferte kWh je Produkt | Ihre Abrechnung: Lieferungen an Letztverbraucher, ohne Verkäufe an Weiterverteiler |
| Entwertete Herkunftsnachweise | Ihr Konto im Herkunftsnachweisregister, nach Land und Produkt |
| Einkäufe bekannter Herkunft | Ihr Vorlieferant gibt einen Mix und einen CO₂-Wert dafür weiter |
| Mieterstrom | Die gemessenen, nach dem EEG geförderten kWh aller Gebäude zusammen |

Der EEG-geförderte Anteil ist der aus der Stromerzeugung in Deutschland. Sie geben ihn nicht noch einmal ein.

Nehmen Sie den bereinigten Mix unbekannter Herkunft. Der unbereinigte ENTSO-E-Mix enthält weit mehr Erneuerbare, die
schon an anderer Stelle ausgewiesen werden, und den Zahlen allein ist das nicht anzusehen.

## Ein Fall {#case}

```json
{
  "reference": {
    "year": 2025,
    "source": "BDEW, 13.04.2026",
    "german": {"shares": {"coal": 22.3, "natural_gas": 14.7, "other_fossil": 1.4, "renewable": 10.7, "eeg": 50.9}, "co2": 300},
    "unknown": {"shares": {"nuclear": 3.7, "coal": 64.4, "natural_gas": 27.4, "other_fossil": 2.7, "renewable": 1.8}, "co2": 775}
  },
  "portfolio": {
    "year": 2025,
    "rest": {
      "kwh": 60000000,
      "guarantees": {},
      "purchases": [
        {"kwh": 20000000, "from": {"shares": {"coal": 35, "natural_gas": 65}, "co2": 560}},
        {"from": "unknown"}
      ]
    },
    "products": {
      "Ökostrom": {"kwh": 39999100, "guarantees": {"NO": 30000, "AT": 10000}}
    },
    "tenant_kwh": 120000
  }
}
```

Der Mix unter `unknown` enthält Beispielwerte.

| Feld | Bedeutung |
|---|---|
| `shares` | % je Energieträger, zusammen genau 100. Energieträger: `nuclear`, `coal`, `natural_gas`, `other_fossil`, `tenant_eeg`, `renewable`, `eeg` |
| `co2` | g je kWh des ganzen Mixes |
| `rest` | Was Kunden ohne Produkt mit eigenem Mix verbraucht haben |
| `products` | Produkte mit eigenem Mix, nach Namen |
| `guarantees` | Entwertete Herkunftsnachweise in MWh je Land (zwei Großbuchstaben) |
| `purchases` | Herkunft der kWh, die kein Nachweis deckt: ein Mix oder `"unknown"`. Einer darf `kwh` weglassen: Er steht für alles, was übrig bleibt |
| `tenant_kwh` | Mieterstrom aller Gebäude, zusätzlich zu den Lieferungen |

`rest`, `products`, `guarantees`, `purchases` und `tenant_kwh` dürfen fehlen. Anteile und CO₂ sind Zahlen oder Text mit
höchstens 4 Nachkommastellen; kWh und MWh sind ganze Zahlen.

Ein unbekanntes, fehlendes oder doppeltes Feld ist ein Fehler. So macht ein verschriebenes `guarantee` nie still aus einem
grünen Produkt ein graues.

## In Rust {#rust}

Mit dem Feature `serde`:

```rust
use stromkennzeichnung::Case;

# fn read(json: &str) -> Result<(), Box<dyn std::error::Error>> {
let case: Case = serde_json::from_str(json)?;
let label = case.label()?;
println!("{}", serde_json::to_string_pretty(&label)?);
# Ok(())
# }
```

Als JSON hat die Kennzeichnung `year`, `source`, `total`, `sales`, `products`, `remaining`, `german`, `unknown` und
`register`. Ein Mix, den es nicht gibt, ist `null`. Anteile, CO₂ und Abfall sind Text, damit kein Leser sie in
Binärbrüche verwandelt.

## Was abgelehnt wird {#refused}

| Eingabe | Warum |
|---|---|
| Ein Jahr vor 2023 | Es galten andere Regeln |
| Portfolio und veröffentlichte Werte aus verschiedenen Jahren | Die Kennzeichnung wäre falsch, ohne dass man es sieht |
| Ein Mix, der nicht 100 % ergibt | Veröffentlichte Mixe tun es; nichts wird umgerechnet |
| kWh ohne Herkunft oder mehr Herkunft als kWh | Schreiben Sie `{"from": "unknown"}`, wenn der Rest unbekannt ist |
| Mehr Nachweise als die auf ganze MWh aufgerundete Lieferung | § 30 Abs. 1 HkRNDV |
| Ein eingekaufter Mix mit mehr Erneuerbaren, als Strom unbekannter Herkunft hat, auf ganze Prozent aufgerundet | Erneuerbare brauchen entwertete Nachweise (§ 42 Abs. 5 EnWG) |
| `eeg` oder `tenant_eeg` in einem eingekauften Mix | Alle Kunden erhalten denselben EEG-geförderten Anteil; Mieterstrom hat ein eigenes Feld |
| Mehr als 1.000.000.000.000 kWh | Doppelt so viel, wie Deutschland im Jahr verbraucht |

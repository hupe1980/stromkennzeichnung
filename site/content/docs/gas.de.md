+++
title = "Gas und Wasserstoff"
description = "Was Gasrechnungen seit 1. Januar 2027 zeigen müssen (§ 42d EnWG): erneuerbare und kohlenstoffarme Anteile, Wasserstoff und CO₂ je kWh, und wie man sie berechnet."
slug = "gaskennzeichnung"
weight = 35

[extra]
search_title = "Gaskennzeichnung nach § 42d EnWG: Gas und Wasserstoff"
+++

Die Gas- und Wasserstoffkennzeichnung sagt Kunden, wie viel ihres Gases erneuerbar oder kohlenstoffarm war und wie viel CO₂
es verursacht hat. Seit dem 1. Januar 2027 schuldet sie jeder, der in Deutschland Gas oder Wasserstoff an Letztverbraucher
liefert: § 42d EnWG ([BGBl. 2026 I Nr. 439](https://www.recht.bund.de/bgbl/1/2026/439/VO.html), Art. 1 Nr. 71).

## Was muss sie zeigen? {#content}

| Was | Für welche kWh | Wo | Grundlage |
|---|---|---|---|
| Den produktspezifischen Mix | Was der Lieferant diesem Kunden im abgerechneten Zeitraum geliefert hat | In oder bei jeder Rechnung | § 42d Abs. 1 Satz 1 |
| Den lieferantenbezogenen Mix in Deutschland | Alle Lieferungen an Letztverbraucher im vergangenen Kalenderjahr | Bei der Rechnung oder auf der Website, wenn die Rechnung darauf hinweist | Abs. 1 Satz 2 Nr. 1, Abs. 4 |
| Den lieferantenbezogenen Mix in allen Mitgliedstaaten | Dasselbe, wenn der Lieferant auch in anderen EU-Staaten tätig ist | Wie oben | Abs. 1 Satz 2 Nr. 2 |
| Das CO₂ jedes dieser Mixe | Wie oben | Wie oben | Abs. 3 |

Jeder Mix hat sechs Kategorien (Abs. 2): Gas und Wasserstoff, jeweils aus erneuerbaren Quellen, kohlenstoffarm und alles
Übrige. Deponiegas, Klärgas, Biomethan und synthetisches Methan aus erneuerbarem Wasserstoff sind erneuerbares Gas. Dem Gas
beigemischter Wasserstoff ist zusätzlich getrennt anzugeben.

Anders als die Stromkennzeichnung hat sie keinen deutschen Durchschnitt, keinen EEG-geförderten Anteil, keinen radioaktiven Abfall und keine Länderliste.

## Was zeigt eine Gasrechnung? {#bill}

Bei einem Tarif zeigt die Rechnung dessen Mix, nach einem Wechsel beide, gewichtet nach kWh. Hier 3.000 kWh Erdgas, danach 9.000 kWh mit 10 % Biomethan:

```rust
use rust_decimal_macros::dec;
use stromkennzeichnung::Error;
use stromkennzeichnung::gas::{self, Mix, Source};

fn main() -> Result<(), Error> {
    let biomethane = Mix::of(Source::RenewableGas, dec!(0))?;
    let natural_gas = Mix::of(Source::OtherGas, dec!(181.4))?;
    let tariff = Mix::blend([(dec!(10), biomethane), (dec!(90), natural_gas)])?;

    let bill = gas::bill([(3_000, natural_gas), (9_000, tariff)])?;
    assert_eq!(bill.share(Source::RenewableGas).percent, dec!(7.5));
    println!("{bill}");
    Ok(())
}
```

```text
Produktspezifischer Energieträgermix (12000 kWh)

Gas aus erneuerbaren Quellen            7.5 %
Kohlenstoffarmes Gas                    0.0 %
Sonstiges Gas (Restmix)                92.5 %
Wasserstoff aus erneuerbaren Quellen    0.0 %
Kohlenstoffarmer Wasserstoff            0.0 %
Sonstiger Wasserstoff (Restmix)         0.0 %
CO₂ in g/kWh                              168
```

## Was zeigt der Lieferant einmal im Jahr? {#year}

```sh
uvx stromkennzeichnung --gas --example gas.json
uvx stromkennzeichnung --gas gas.json
```

Der erste Befehl schreibt einen Fall mit zwei Gastarifen, einem Wasserstoffnetz und Kunden in Österreich, der zweite gibt ihn
aus. In Python:

```python
import stromkennzeichnung as sk

biomethane: sk.gas.Mix = {"shares": {"renewable_gas": 100}, "co2": 0}
natural_gas: sk.gas.Mix = {"shares": {"other_gas": 100}, "co2": 181.4}
tariff: sk.gas.Blend = {"blend": [{"percent": 10, "of": biomethane}, {"percent": 90, "of": natural_gas}]}

# Die Rechnung eines Kunden.
bill = sk.gas.bill([(3_000, natural_gas), (9_000, tariff)])
assert str(bill.share("renewable_gas").percent) == "7.5"

# Das Jahr des Lieferanten.
label = sk.gas.label(
    portfolio={
        "year": 2026,
        "products": {
            "Erdgas": {"network": "gas", "kwh": 900_000_000, "purchases": [{"from": "residual"}]},
            "Biogas 10": {
                "network": "gas",
                "kwh": 100_000_000,
                "guarantees": [{"source": "renewable_gas", "mwh": 10_000, "co2": 0}],
                "purchases": [{"from": "residual"}],
            },
        },
    },
    reference={"year": 2026, "source": "example", "evidence": "required", "gas": natural_gas},
)
assert str(label.germany.share("renewable_gas").percent) == "1.0"
```

| Feld | Bedeutung |
|---|---|
| `network` | `gas` oder `hydrogen` für ein Netz, das nichts anderes führt |
| `guarantees` | Entwertete Herkunftsnachweise: `source`, `mwh` und `co2` in g/kWh |
| `hydrogen_limit` | % Wasserstoff nach Energie, die das Gasnetz führen darf; nötig bei Nachweisen für Wasserstoff |
| `purchases` | Die Herkunft aller übrigen kWh: ein Mix, `{"blend": […]}`, `{"exchange": …}` oder `"residual"`. Einer darf `kwh` weglassen |
| `abroad` | Lieferungen in anderen Mitgliedstaaten nach Ländercode, mit dem dortigen Restmix als Mix |
| `evidence` | Ob erneuerbare und kohlenstoffarme Anteile Nachweise brauchen: `required` oder `not_yet` |
| `gas`, `hydrogen` | Der Restenergieträgermix für jedes Netz |

Energieträger sind `renewable_gas`, `low_carbon_gas`, `other_gas`, `renewable_hydrogen`, `low_carbon_hydrogen` und
`other_hydrogen`. Anteile und CO₂ dürfen 8 Nachkommastellen haben.

## Wann sind Herkunftsnachweise nötig? {#proof}

Erneuerbare und kohlenstoffarme Anteile am lieferantenbezogenen Mix in Deutschland brauchen entwertete Herkunftsnachweise,
aber erst, wenn das Gasregister des Umweltbundesamts in Betrieb ist (Abs. 5). Bis dahin kann das Umweltbundesamt ein anderes
System zulassen, dessen Nachweise dann an ihre Stelle treten (Abs. 6). Was gilt, geben Sie mit `evidence` an; angenommen
wird nichts. Bei `required`:

- Ein Einkauf mit erneuerbarem oder kohlenstoffarmem Anteil wird abgelehnt. Geben Sie stattdessen seine Nachweise ein.
- Zahlen einer Gasbörse oder eines Lieferanten außerhalb der EU dürfen wie veröffentlicht genutzt werden (Abs. 1 Satz 3).
  Kennzeichnen Sie sie mit `exchange`.

Immer gilt: Nachweise für Wasserstoff zählen bei Gas nur so weit, wie das Netz ihn führen darf, und Nachweise für Gas nie für
ein Wasserstoffnetz (Abs. 5 Satz 2 und 3).

## Was ist der Restenergieträgermix? {#residual}

Wo kein Nachweis zu bekommen ist, tritt im lieferantenbezogenen Mix der Restenergieträgermix des Vorjahres ein (Abs. 7). Bis
zum 30. Juni 2027 darf stattdessen die feste Bezeichnung des Gesetzes stehen: Geben Sie 100 % `other_gas` ein, dessen Name
auf der Kennzeichnung diese Bezeichnung ist.

Dieses Paket enthält keinen Restenergieträgermix: Sie geben einen ein und nennen seine Quelle. Das Gesetz sagt nicht, ob das
„Vorjahr“ das Jahr der Kennzeichnung ist oder das davor; beides wird angenommen.

## Wie viel CO₂ hat Erdgas je kWh? {#co2}

181,4 g je abgerechneter kWh. Gas wird nach dem Brennwert abgerechnet, und die [EBeV 2030](https://www.gesetze-im-internet.de/ebev_2030/) setzt für Erdgas 0,0558 t CO₂ je GJ und 3,2508
GJ je MWh Brennwert an. Die verbreiteten 201 g/kWh gehören zum Heizwert und wären auf einer Rechnung um
11 % zu hoch. Beides ist allein die Verbrennung, ohne Förderung und Transport.

Das Gesetz nennt keine Werte; jeder Mix, den Sie eingeben, bringt deshalb seinen eigenen mit.

## Was legt dieses Paket selbst fest? {#open}

Darstellung und Verfahren regelt das Gesetz nicht: Das kann eine Verordnung oder das Umweltbundesamt tun (Abs. 9), beim
Format der jährlichen Meldung das Umweltbundesamt (Abs. 8). Hier gilt:

- Anteile haben eine Nachkommastelle und ergeben 100 %, [wie bei der Stromkennzeichnung](@/docs/rules.de.md#rounding).
- Beigemischter Wasserstoff steht in % dessen, was aus Gasnetzen kam.
- Die Kennzeichnung als JSON enthält die Werte für die jährliche Meldung: die lieferantenbezogenen Mixe, jeden Tarif mit
  seinen kWh und die kWh, die Nachweise decken.

## Quellen {#sources}

- [BGBl. 2026 I Nr. 439](https://www.recht.bund.de/bgbl/1/2026/439/VO.html), das Gesetz
- [Bundestagsdrucksache 21/5440](https://dserver.bundestag.de/btd/21/054/2105440.pdf), Seiten 214 bis 216, seine Begründung
- [GWKHV](https://www.gesetze-im-internet.de/gwkhv/), das Herkunftsnachweisregister für Gas
- [Richtlinie (EU) 2024/1788](https://eur-lex.europa.eu/eli/dir/2024/1788/oj/deu), Anhang I Nummer 5

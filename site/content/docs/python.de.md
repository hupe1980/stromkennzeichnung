+++
title = "Python"
description = "Strom-, Gas- und Wasserstoffkennzeichnung in Python berechnen: Dictionarys hinein, Decimal heraus, typisiert, mit Befehl."
weight = 40

[extra]
search_title = "Stromkennzeichnung in Python berechnen"
+++

## Installieren {#install}

```sh
pip install stromkennzeichnung
```

Für CPython 3.11 und neuer, mit freiem Threading ab 3.14, ohne Abhängigkeiten.

## Eine Kennzeichnung {#label}

`label` nimmt die beiden Teile [eines Falls](@/docs/data.de.md) als Dictionarys. Anteile und CO₂ dürfen `Decimal`,
`float`, `int` oder Text sein; kWh und MWh sind ganze Zahlen jeden Typs, auch von `numpy`.

```python
import stromkennzeichnung as sk

reference: sk.Reference = {
    "year": 2025,
    "source": "BDEW, 13.04.2026",
    # Stromerzeugung in Deutschland, jeden April veröffentlicht.
    "german": {
        "shares": {"coal": 22.3, "natural_gas": 14.7, "other_fossil": 1.4, "renewable": 10.7, "eeg": 50.9},
        "co2": 300,
    },
    # Strom unbekannter Herkunft: Beispielwerte; die echten stellt der BDEW Lieferanten bereit.
    "unknown": {
        "shares": {"nuclear": 3.7, "coal": 64.4, "natural_gas": 27.4, "other_fossil": 2.7, "renewable": 1.8},
        "co2": 775,
    },
}
portfolio: sk.Portfolio = {
    "year": 2025,
    "rest": {"kwh": 60_000_000, "purchases": [{"from": "unknown"}]},
    "products": {"Ökostrom": {"kwh": 39_999_100, "guarantees": {"NO": 40_000}}},
}
label = sk.label(portfolio, reference)
print(label)
```

`sk.load("case.json")` liest beides aus einer Datei.

## Ihre Werte {#figures}

```python
green = label.products[0]  # oder label.product("Ökostrom")
shares = {share.source: str(share.percent) for share in green.shares}
assert (shares["renewable"], shares["eeg"]) == ("49.1", "50.9")
assert [(c.country, str(c.percent)) for c in green.countries] == [("NO", "100.0")]

# Was eine Rechnung zeigen muss: mit dem Produkt und ohne.
assert [mix.kind for mix in label.bill("Ökostrom")] == ["total", "product", "remaining", "german", "unknown"]
assert [mix.kind for mix in label.bill()] == ["total", "remaining", "german", "unknown"]

assert label.register.guaranteed_kwh == 39_999_100
```

| Element | Inhalt |
|---|---|
| `total`, `sales`, `products`, `remaining`, `german` | Die Mixe; `sales` oder `remaining` ist `None`, wo die Kennzeichnung keinen hat |
| `unknown` | Der Mix, mit dem Strom unbekannter Herkunft gerechnet wurde, oder `None` |
| `product(name)` | Ein Produkt oder `None` |
| `bill(*products)` | Die Mixe für die Rechnung eines Kunden |
| `tenants(tenant_kwh=…, rest_kwh=…, product=None)` | Der Mix eines Gebäudes mit Mieterstrom |
| `register` | Die drei Werte für das Register |
| `to_dict()`, `to_json()` | Die ganze Kennzeichnung als einfache Daten, Dezimalzahlen als Text |

Ein Mix hat `kind`, `name`, `product`, `kwh`, `shares`, `co2`, `waste`, `countries` und `basis`; ein Anteil hat `source`,
`name`, `percent` und `exact`. Alles ist typisiert. Annotieren Sie die Dictionarys wie
oben, dann findet eine Typprüfung ein verschriebenes Feld, bevor das Programm läuft.

## Fehler {#errors}

Eine Eingabe, die nicht aufgeht, löst `LabelError` aus, einen `ValueError`:

```python
portfolio["rest"] = {"kwh": 60_000_001, "purchases": [{"kwh": 60_000_000, "from": "unknown"}]}
try:
    sk.label(portfolio, reference)
except sk.LabelError as error:
    assert str(error) == (
        "the rest: 60000001 kWh delivered, 0 kWh covered by guarantees and 60000000 kWh by purchases: "
        "1 kWh without origin"
    )
```

## Der Befehl {#command}

| Befehl | Ausgabe |
|---|---|
| `stromkennzeichnung case.json` | Die Kennzeichnung als Tabelle |
| `stromkennzeichnung case.json --json` | Die Kennzeichnung als JSON |
| `stromkennzeichnung --example case.json` | Schreibt einen Fall zum Anfangen; überschreibt nie eine Datei |
| `--gas` bei jedem davon | Dasselbe für [Gas und Wasserstoff](@/docs/gas.de.md) |

Bei einem Fehler endet er mit 1 und einer Zeile auf stderr, bei falschem Aufruf mit 2.

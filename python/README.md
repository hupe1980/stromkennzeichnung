# stromkennzeichnung

Compute the German electricity label (Stromkennzeichnung, § 42 EnWG) in Python: every energy mix a supplier must publish,
with CO₂ and radioactive waste per kWh, from what it delivered and purchased in a year. `stromkennzeichnung.gas` does the
same for gas and hydrogen (§ 42d EnWG, since 2027-01-01).

**[The label explained](https://hupe1980.github.io/stromkennzeichnung/docs/electricity-label/)** ·
**[Documentation](https://hupe1980.github.io/stromkennzeichnung/docs/python/)**
([deutsch](https://hupe1980.github.io/stromkennzeichnung/de/docs/python/)) ·
**[Source code](https://github.com/hupe1980/stromkennzeichnung)**

## A label from a file

```sh
uvx stromkennzeichnung --example case.json   # writes a case to start from
uvx stromkennzeichnung case.json             # prints the label; --json for JSON
```

## In a program

```sh
pip install stromkennzeichnung
```

```python
import stromkennzeichnung as sk

reference: sk.Reference = {
    "year": 2025,
    "source": "BDEW, 13.04.2026",
    # The German average, published every April.
    "german": {
        "shares": {"coal": 22.3, "natural_gas": 14.7, "other_fossil": 1.4, "renewable": 10.7, "eeg": 50.9},
        "co2": 300,
    },
    # Electricity of unknown origin: example values; the BDEW gives suppliers the real ones.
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

for mix in label.bill("Ökostrom"):  # what this customer's bill must show
    print(mix.name, mix.co2, "g/kWh")
    for share in mix.shares:
        print(" ", share.name, share.percent, "%")
```

Gas and hydrogen, where a bill shows what this customer got:

```python
biomethane: sk.gas.Mix = {"shares": {"renewable_gas": 100}, "co2": 0}
natural_gas: sk.gas.Mix = {"shares": {"other_gas": 100}, "co2": 181.4}
tariff: sk.gas.Blend = {"blend": [{"percent": 10, "of": biomethane}, {"percent": 90, "of": natural_gas}]}
print(sk.gas.bill([(3_000, natural_gas), (9_000, tariff)]))
```

[The page on gas and hydrogen](https://hupe1980.github.io/stromkennzeichnung/docs/gas-label/) has the supplier's yearly mix.

Shares are `decimal.Decimal` and add up to exactly 100. Input that does not add up raises `LabelError`, which names the
delivery, the figure and the amount. The package is typed and has no dependencies; wheels cover CPython 3.11 and
newer, free-threaded from 3.14.

Names from your data, such as product names, are returned as given: escape them before you put them into HTML.

Not legal advice. Dual-licensed under MIT or Apache-2.0.

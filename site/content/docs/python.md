+++
title = "Python"
description = "Compute the German electricity, gas and hydrogen label in Python: dictionaries in, Decimal out, typed, with a command."
weight = 40

[extra]
search_title = "The German electricity label in Python"
+++

## Install {#install}

```sh
pip install stromkennzeichnung
```

For CPython 3.11 and newer, free-threaded from 3.14, without dependencies.

## A label {#label}

`label` takes the two parts of [a case](@/docs/data.md) as dictionaries. Shares and CO₂ may be `Decimal`, `float`, `int`
or text; kWh and MWh are whole numbers of any type, `numpy`'s too.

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
```

`sk.load("case.json")` reads both from a file.

## Its figures {#figures}

```python
green = label.products[0]  # or label.product("Ökostrom")
shares = {share.source: str(share.percent) for share in green.shares}
assert (shares["renewable"], shares["eeg"]) == ("49.1", "50.9")
assert [(c.country, str(c.percent)) for c in green.countries] == [("NO", "100.0")]

# What a bill must show: with the product, and without one.
assert [mix.kind for mix in label.bill("Ökostrom")] == ["total", "product", "remaining", "german", "unknown"]
assert [mix.kind for mix in label.bill()] == ["total", "remaining", "german", "unknown"]

assert label.register.guaranteed_kwh == 39_999_100
```

| Member | Content |
|---|---|
| `total`, `sales`, `products`, `remaining`, `german` | The mixes; `sales` or `remaining` is `None` where the label has none |
| `unknown` | The mix that electricity of unknown origin was counted with, or `None` |
| `product(name)` | One product, or `None` |
| `bill(*products)` | The mixes for a customer's bill |
| `tenants(tenant_kwh=…, rest_kwh=…, product=None)` | The mix of a building with tenant electricity |
| `register` | The three figures for the register |
| `to_dict()`, `to_json()` | The whole label as plain data, decimals as text |

A mix has `kind`, `name`, `product`, `kwh`, `shares`, `co2`, `waste`, `countries` and `basis`; a share has `source`,
`name`, `percent` and `exact`. Everything is typed. Annotate the dictionaries as above, and a type checker finds a
misspelt field before the program runs.

## Errors {#errors}

Input that does not add up raises `LabelError`, a `ValueError`:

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

## The command {#command}

| Command | Output |
|---|---|
| `stromkennzeichnung case.json` | The label as a table |
| `stromkennzeichnung case.json --json` | The label as JSON |
| `stromkennzeichnung --example case.json` | Writes a case to start from; never overwrites a file |
| `--gas` with any of them | The same for [gas and hydrogen](@/docs/gas.md) |

It exits with 1 and one line on stderr if it fails, and with 2 for wrong usage.

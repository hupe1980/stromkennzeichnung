+++
title = "The data"
description = "Where to get each input for a German electricity label, how a case looks as JSON, and which input is refused."
weight = 20

[extra]
search_title = "Data for the German electricity label: sources and JSON format"
+++

## Where it is from {#sources}

| Input | Where to get it |
|---|---|
| German average with its CO₂ | The BDEW publishes it every April |
| Mix of unknown origin with its CO₂ | The BDEW's data platform, for registered suppliers ("ENTSO-E-Mix, bereinigt") |
| Delivered kWh by product | Your billing: deliveries to end customers, without sales to resellers |
| Cancelled guarantees of origin | Your account in the register of guarantees of origin, by country and product |
| Purchases with a known origin | Your upstream supplier passes on a mix and one CO₂ figure for it |
| Tenant electricity | The metered kWh supported under the EEG, all buildings together |

The EEG-supported share is the one in the German average. You do not enter it a second time.

Use the adjusted mix of unknown origin. The unadjusted ENTSO-E mix holds far more renewables, which are already shown
elsewhere, and nothing in the figures alone gives it away.

## A case {#case}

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

The mix under `unknown` holds example values.

| Field | Meaning |
|---|---|
| `shares` | % by source, adding up to exactly 100. Sources: `nuclear`, `coal`, `natural_gas`, `other_fossil`, `tenant_eeg`, `renewable`, `eeg` |
| `co2` | g per kWh of the whole mix |
| `rest` | What customers without a product of its own mix used |
| `products` | Products with their own mix, by name |
| `guarantees` | Cancelled guarantees in MWh by country (two capital letters) |
| `purchases` | Origin of the kWh that no guarantee covers: a mix, or `"unknown"`. One of them may leave out `kwh`: it stands for all that is left |
| `tenant_kwh` | Tenant electricity of all buildings, on top of the deliveries |

You may leave out `rest`, `products`, `guarantees`, `purchases` and `tenant_kwh`. Shares and CO₂ are numbers or text with
at most 4 decimals; kWh and MWh are whole numbers.

An unknown, missing or doubled field is an error. That way a misspelt `guarantee` never turns a green product grey in
silence.

## In Rust {#rust}

With the feature `serde`:

```rust
use stromkennzeichnung::Case;

# fn read(json: &str) -> Result<(), Box<dyn std::error::Error>> {
let case: Case = serde_json::from_str(json)?;
let label = case.label()?;
println!("{}", serde_json::to_string_pretty(&label)?);
# Ok(())
# }
```

The label as JSON has `year`, `source`, `total`, `sales`, `products`, `remaining`, `german`, `unknown` and `register`. A
mix that does not exist is `null`. Shares, CO₂ and waste are text, so no reader turns them into binary fractions.

## What is refused {#refused}

| Input | Why |
|---|---|
| A year before 2023 | Other rules applied |
| Portfolio and reference figures of different years | The label would be wrong without a sign of it |
| A mix that does not add up to 100 % | Published mixes do; nothing is scaled |
| kWh without origin, or more origin than kWh | Say `{"from": "unknown"}` if the rest is unknown |
| More guarantees than the delivery rounded up to whole MWh | § 30 Abs. 1 HkRNDV |
| A purchased mix with more renewables than electricity of unknown origin has, rounded up to whole percent | Renewables need cancelled guarantees (§ 42 Abs. 5 EnWG) |
| `eeg` or `tenant_eeg` in a purchased mix | Every customer gets the same EEG-supported share; tenant electricity has its own field |
| More than 1,000,000,000,000 kWh | Twice what Germany uses in a year |

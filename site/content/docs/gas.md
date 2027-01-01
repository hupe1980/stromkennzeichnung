+++
title = "Gas and hydrogen"
description = "What gas bills in Germany must show since 1 January 2027 (§ 42d EnWG): renewable and low-carbon shares, hydrogen and CO₂ per kWh, and how to compute them."
slug = "gas-label"
weight = 35

[extra]
search_title = "German gas and hydrogen label (§ 42d EnWG) explained"
+++

The label for gas and hydrogen (Gas- und Wasserstoffkennzeichnung) tells customers how much of their gas was renewable or
low-carbon, and how much CO₂ it caused. Every supplier of gas or hydrogen to end customers in Germany has owed it since
1 January 2027: § 42d EnWG ([BGBl. 2026 I Nr. 439](https://www.recht.bund.de/bgbl/1/2026/439/VO.html), Art. 1 Nr. 71).

## What must it show? {#content}

| What | Of which kWh | Where | Basis |
|---|---|---|---|
| The product mix | What the supplier delivered to this customer in the billed period | In or with every bill | § 42d Abs. 1 Satz 1 |
| The supplier's mix in Germany | Everything delivered to end customers in the last calendar year | With the bill, or on the website if the bill says where | Abs. 1 Satz 2 Nr. 1, Abs. 4 |
| The supplier's mix in all member states | The same, for a supplier that is active in other EU states | As above | Abs. 1 Satz 2 Nr. 2 |
| CO₂ of each of them | As above | As above | Abs. 3 |

Each mix has six categories (Abs. 2): gas and hydrogen, each from renewable sources, low-carbon, and all other. Landfill
gas, sewage gas, biomethane and synthetic methane from renewable hydrogen are renewable gas. Hydrogen blended into gas
must also be named apart.

Unlike the electricity label, it has no German average, no EEG-supported share, no radioactive waste and no list of countries.

## What does a gas bill show? {#bill}

With one tariff, a bill shows the tariff's mix. After a change it shows both, weighted by kWh. Here 3,000 kWh of natural gas, then 9,000 kWh with 10 % biomethane:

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

## What does the supplier show once a year? {#year}

```sh
uvx stromkennzeichnung --gas --example gas.json
uvx stromkennzeichnung --gas gas.json
```

The first command writes a case with two gas tariffs, a hydrogen network and customers in Austria; the second prints it.
In Python:

```python
import stromkennzeichnung as sk

biomethane: sk.gas.Mix = {"shares": {"renewable_gas": 100}, "co2": 0}
natural_gas: sk.gas.Mix = {"shares": {"other_gas": 100}, "co2": 181.4}
tariff: sk.gas.Blend = {"blend": [{"percent": 10, "of": biomethane}, {"percent": 90, "of": natural_gas}]}

# A customer's bill.
bill = sk.gas.bill([(3_000, natural_gas), (9_000, tariff)])
assert str(bill.share("renewable_gas").percent) == "7.5"

# The supplier's year.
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

| Field | Meaning |
|---|---|
| `network` | `gas`, or `hydrogen` for a network that carries nothing else |
| `guarantees` | Cancelled guarantees of origin: `source`, `mwh`, and `co2` in g/kWh |
| `hydrogen_limit` | % of hydrogen by energy that the gas network may carry; needed with guarantees for hydrogen |
| `purchases` | The origin of all other kWh: a mix, `{"blend": […]}`, `{"exchange": …}` or `"residual"`. One may leave out `kwh` |
| `abroad` | Deliveries in other member states, by country code, with that country's residual mix as a mix |
| `evidence` | Whether renewable and low-carbon shares need guarantees: `required` or `not_yet` |
| `gas`, `hydrogen` | The residual mix for each network |

Sources are `renewable_gas`, `low_carbon_gas`, `other_gas`, `renewable_hydrogen`, `low_carbon_hydrogen` and
`other_hydrogen`. Shares and CO₂ may have 8 decimals.

## When are guarantees of origin needed? {#proof}

Renewable and low-carbon shares of the supplier's mix in Germany need cancelled guarantees of origin, but only once the
Umweltbundesamt's register for gas is running (Abs. 5). Until then the Umweltbundesamt may name another system, whose
certificates then take their place (Abs. 6). Say which applies with `evidence`; nothing is assumed. Once it is `required`:

- A purchase with a renewable or low-carbon share is refused. Enter its guarantees instead.
- Figures of a gas exchange or of a supplier outside the EU may be used as published (Abs. 1 Satz 3). Mark them with
  `exchange`.

Always: guarantees for hydrogen count in gas only up to what the network may carry, and guarantees for gas never count for
a hydrogen network (Abs. 5 Satz 2 and 3).

## What is the residual mix? {#residual}

Where no guarantee can be had, the supplier's mix takes the residual mix of the year before (Restenergieträgermix, Abs. 7).
Until 30 June 2027 the law's fixed wording may stand instead: enter 100 % `other_gas`, whose name on the label is that
wording.

This package contains no residual mix: you enter one and name its source. The law does not say whether "the year before" is the
label's year or the one before it; both are accepted.

## How much CO₂ does natural gas have per kWh? {#co2}

181.4 g per kWh as billed. Gas is billed by its gross calorific value (Brennwert), and the
[EBeV 2030](https://www.gesetze-im-internet.de/ebev_2030/) gives natural gas 0.0558 t CO₂ per GJ and 3.2508 GJ per MWh of
it. The common figure of 201 g/kWh belongs to the net calorific value (Heizwert) and would overstate a bill by 11 %. Both are combustion alone, without production and transport.

The law gives no figures, so each mix you enter brings its own.

## What does this package decide itself? {#open}

The law sets neither form nor method: a regulation or the Umweltbundesamt may (Abs. 9), as the Umweltbundesamt may for the
format of the yearly report (Abs. 8). Here:

- Shares have one decimal and add up to 100 %, [as on the electricity label](@/docs/rules.md#rounding).
- Blended hydrogen is given in % of what came from gas networks.
- The label as JSON holds the figures for the yearly report: the supplier's mixes, each tariff with its kWh, and the kWh that
  guarantees cover.

## Sources {#sources}

- [BGBl. 2026 I Nr. 439](https://www.recht.bund.de/bgbl/1/2026/439/VO.html), the law
- [Bundestag paper 21/5440](https://dserver.bundestag.de/btd/21/054/2105440.pdf), pages 214 to 216, its reasons
- [GWKHV](https://www.gesetze-im-internet.de/gwkhv/), the register for guarantees of origin for gas
- [Directive (EU) 2024/1788](https://eur-lex.europa.eu/eli/dir/2024/1788/oj/eng), Annex I point 5

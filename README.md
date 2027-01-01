# stromkennzeichnung

[![crates.io](https://img.shields.io/crates/v/stromkennzeichnung.svg)](https://crates.io/crates/stromkennzeichnung)
[![PyPI](https://img.shields.io/pypi/v/stromkennzeichnung.svg)](https://pypi.org/project/stromkennzeichnung/)
[![docs.rs](https://img.shields.io/docsrs/stromkennzeichnung)](https://docs.rs/stromkennzeichnung)
[![CI](https://github.com/hupe1980/stromkennzeichnung/actions/workflows/ci.yml/badge.svg)](https://github.com/hupe1980/stromkennzeichnung/actions/workflows/ci.yml)

Compute the German electricity label (Stromkennzeichnung, § 42 EnWG) and the label for gas and hydrogen (§ 42d EnWG)
in Rust, in Python or on the command line.

Every supplier in Germany must tell its customers which energy sources their electricity came from, and how much CO₂ and
radioactive waste it caused. From what you delivered and purchased in a year, this library computes every energy mix the law
asks for.

**[Website](https://hupe1980.github.io/stromkennzeichnung/)**
([deutsch](https://hupe1980.github.io/stromkennzeichnung/de/)) ·
**[The label explained](https://hupe1980.github.io/stromkennzeichnung/docs/electricity-label/)** ·
**[The rules](https://hupe1980.github.io/stromkennzeichnung/docs/rules/)** ·
**[Gas and hydrogen](https://hupe1980.github.io/stromkennzeichnung/docs/gas-label/)** ·
**[API reference](https://docs.rs/stromkennzeichnung)**

## A label from a file

```sh
uvx stromkennzeichnung --example case.json   # writes a case to start from
uvx stromkennzeichnung case.json             # prints the label; --json for JSON
```

## In Rust

```sh
cargo add stromkennzeichnung
cargo add rust_decimal rust_decimal_macros   # for dec!(…)
```

```rust
use rust_decimal_macros::dec;
use stromkennzeichnung::Source::*;
use stromkennzeichnung::{Delivery, Error, Mix, Origin, Portfolio, Reference};

fn main() -> Result<(), Error> {
    // The German average for 2025, published by the BDEW.
    let german = [
        (Coal, dec!(22.3)),
        (NaturalGas, dec!(14.7)),
        (OtherFossil, dec!(1.4)),
        (Renewable, dec!(10.7)),
        (Eeg, dec!(50.9)),
    ];
    // Electricity of unknown origin: example values; the BDEW gives suppliers the real ones.
    let unknown = [
        (Nuclear, dec!(3.7)),
        (Coal, dec!(64.4)),
        (NaturalGas, dec!(27.4)),
        (OtherFossil, dec!(2.7)),
        (Renewable, dec!(1.8)),
    ];
    let reference =
        Reference::new(2025, "BDEW, 13.04.2026", Mix::new(german, dec!(300))?, Mix::new(unknown, dec!(775))?)?;

    let label = Portfolio::new(2025)
        .rest(Delivery::new(60_000_000).remainder(Origin::Unknown))
        .product("Ökostrom", Delivery::new(39_999_100).guarantees("NO", 40_000))
        .label(&reference)?;
    println!("{label}");

    for mix in label.bill(&["Ökostrom"])? {
        // What this customer's bill must show: mix.shares(), mix.co2(), mix.waste(), mix.countries().
        println!("{} ({})", mix.name(), mix.basis());
    }
    Ok(())
}
```

It prints:

```text
Stromkennzeichnung 2025

                                    Gesamt  Ökostrom  Verbleibend  Deutschland  Unbekannt
Kernkraft                            2.2 %     0.0 %        1.8 %        0.0 %      3.7 %
Kohle                               38.7 %     0.0 %       31.6 %       22.3 %     64.4 %
Erdgas                              16.4 %     0.0 %       13.5 %       14.7 %     27.4 %
Sonstige fossile Energieträger       1.6 %     0.0 %        1.3 %        1.4 %      2.7 %
Erneuerbare mit Herkunftsnachweis   41.1 %    49.1 %        0.9 %       10.7 %      1.8 %
Erneuerbare, EEG-gefördert               –    50.9 %       50.9 %       50.9 %          –
CO₂ in g/kWh                           465         0          381          300        775
Radioaktiver Abfall in g/kWh        0.0001    0.0000       0.0000       0.0000     0.0001

Herkunftsnachweise Gesamt: NO 100.0 %
Herkunftsnachweise Ökostrom: NO 100.0 %
Strom unbekannter Herkunft: 60000000 kWh
Bezugsgrößen: BDEW, 13.04.2026
```

[In Python](python/README.md) the same takes one call with two dictionaries.

## Gas and hydrogen

Since 2027-01-01 suppliers of gas and hydrogen owe a label too. Every bill shows what this customer got:

```rust
use rust_decimal_macros::dec;
use stromkennzeichnung::gas::{self, Mix, Source::*};

fn main() -> Result<(), stromkennzeichnung::Error> {
    let biomethane = Mix::of(RenewableGas, dec!(0))?;
    let natural_gas = Mix::of(OtherGas, dec!(181.4))?; // g CO₂ per kWh as billed, by gross calorific value
    let tariff = Mix::blend([(dec!(10), biomethane), (dec!(90), natural_gas)])?;

    let bill = gas::bill([(3_000, natural_gas), (9_000, tariff)])?;
    assert_eq!(bill.share(RenewableGas).percent, dec!(7.5));
    Ok(())
}
```

`gas::Portfolio` computes the supplier's yearly mix, in Germany and in all member states;
`uvx stromkennzeichnung --gas --example gas.json` writes a case for it.
[The page on gas and hydrogen](https://hupe1980.github.io/stromkennzeichnung/docs/gas-label/) explains it.

## What it does

For electricity:

- **Every mix the law names**: total, company sales, each product, remaining, tenants with electricity from their roof, the
  German average, and the mix of unknown origin.
- **The rules behind them**: the EEG-supported share that reduces every other source, unknown origin, guarantees rounded up
  to whole MWh, a single mix where no product differs. Each mix cites its paragraph.
- **Shares that add up to 100 %**, by a stated method. The unrounded share stays readable.
- **What goes on which bill**, for customers with a product, without one, or after a change.
- **The three figures for the register** of guarantees of origin (§ 30 HkRNDV).
- **Input that does not add up is refused**, by name and amount: `product "Ökostrom": 85100 kWh delivered, 85000 kWh
  covered by guarantees and 0 kWh by purchases: 100 kWh without origin`.

The tests reproduce the examples in the BDEW's guide and recompute random portfolios a second way. Figures are exact until
they are rounded once, at the end. A bill only looks up finished mixes: a million take well under a second.

It does not fetch the BDEW's figures, draw charts or file reports. Product names are returned as given: escape them before
you put them into HTML.

Feature `serde`: input and label as JSON. Rust 1.85 or newer.

## Status

Before 1.0 the API can change; the [changelog](CHANGELOG.md) says how. Not legal advice: the law and the authorities
decide.

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).

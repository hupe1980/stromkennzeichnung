+++
title = "Getting started"
description = "From nothing to a printed label with one command and one file, then the same in Rust."
weight = 10

[extra]
search_title = "Compute a German electricity label: getting started"
+++

New to the subject? [The label explained](@/docs/label.md) says what the figures are for.

## From a file {#file}

With [uv](https://docs.astral.sh/uv/) there is nothing to install:

```sh
uvx stromkennzeichnung --example case.json
uvx stromkennzeichnung case.json
```

The first command writes a complete case: the year's published figures, a supplier with one product, purchases from an
upstream supplier and tenant electricity. Replace its values with yours; [The data](@/docs/data.md) says where to get
them. The second prints the label as a table, and with `--json` as JSON.

If something does not add up, there is no label but a message that names the delivery and the amount.

## In Rust {#rust}

```sh
cargo add stromkennzeichnung
cargo add rust_decimal rust_decimal_macros   # for dec!(…)
```

```rust
use rust_decimal_macros::dec;
use stromkennzeichnung::Source::*;
use stromkennzeichnung::{Delivery, Error, Mix, Origin, Portfolio, Reference};

fn main() -> Result<(), Error> {
    // The year's published figures. The mix of unknown origin holds example values here.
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

    // The mix an upstream supplier passed on, and what was delivered.
    let upstream = Mix::new([(Coal, dec!(35)), (NaturalGas, dec!(65))], dec!(560))?;
    let label = Portfolio::new(2025)
        .rest(Delivery::new(60_000_000).purchase(20_000_000, upstream).remainder(Origin::Unknown))
        .product("Ökostrom", Delivery::new(39_999_100).guarantees("NO", 30_000).guarantees("AT", 10_000))
        .tenant_kwh(120_000)
        .label(&reference)?;

    // What the bill of a customer with the product must show.
    for mix in label.bill(&["Ökostrom"])? {
        println!("{}: {} g CO₂/kWh, {} g/kWh", mix.name(), mix.co2(), mix.waste());
        for share in mix.shares() {
            println!("  {}: {} %", share.source.name(), share.percent);
        }
        for share in mix.countries() {
            println!("  {}: {} %", share.country, share.percent);
        }
    }

    // A building with 40,000 kWh from its roof and 60,000 kWh from the grid.
    let tenants = label.tenants(None, 40_000, 60_000)?;
    assert_eq!(tenants.share(TenantEeg).unwrap().percent, dec!(40.0));

    // What the electricity of unknown origin was counted with.
    let unknown = label.unknown().unwrap();
    assert_eq!((unknown.kwh(), unknown.co2()), (Some(40_000_000), dec!(775)));

    // The figures for the register of guarantees of origin.
    assert_eq!(label.register().guaranteed_kwh, 39_999_100);
    Ok(())
}
```

`println!("{label}")` prints the table the command prints. For Python, see [Python](@/docs/python.md).

## Showing a label {#showing}

- Print every mix that `bill` returns, with the year, CO₂, waste and the countries beside it. The law also asks for your
  name and contact details.
- `share.percent` is the figure to print: these add up to exactly 100. Use `share.source.name()` for the name the law
  gives the source.
- Product names and the source of the figures are returned as you gave them. Escape them before you put them into HTML.
- Compute the label once a year and keep it. `bill` only looks up finished mixes.
- The mix of unknown origin comes last ([why](@/docs/rules.md#unknown)). On a tenant's bill, add `label.unknown()` yourself.

# AGENTS.md

The German electricity label (§ 42 EnWG) as a Rust library and a Python package. No I/O in the library, one required
dependency.

| Path | What |
|---|---|
| `src/mix.rs` | `Source`, `Mix`, `Reference`, `Country`: checked when made |
| `src/portfolio.rs` | `Portfolio`, `Delivery`, `Origin`, the checks, and deliveries as sums (`Supply`) |
| `src/label.rs` | `Label` and its mixes: the EEG share, bills, tenants, register, the printed table |
| `src/round.rs` | rounding to one decimal, and closing shares to 100 % |
| `src/json.rs` | the JSON form, `Case` (feature `serde`) |
| `src/error.rs` | one message per rule |
| `tests/guide.rs` | published examples, with their pages |
| `tests/properties.rs` | random portfolios, and a second calculation |
| `tests/site.rs`, `tests/workflows.rs` | what README and website say; what the release chain must keep |
| `examples/case.json` | the example case; `python/src/stromkennzeichnung/example.json` is a copy |
| `python/` | the Python package over PyO3, its own Cargo workspace, and the command |
| `site/` | the website (Zola), in English (`x.md`) and German (`x.de.md`) with the same numbers, terms and code |

`just ci` runs everything CI runs. `just site` serves the website.

## Rules

1. **Cite.** A step names its paragraph; where only the BDEW's guide says how, it names the guide.
2. **Exact until shown.** Integers inside (`i128`: kWh × 1/10,000 % × 1/10,000 %), `Decimal` at the edges, no floats.
   Limits on the input keep every product in range; whoever changes a limit checks the products again.
3. **Nothing assumed.** No default year, no built-in reference figures, no tolerance. What does not add up is an error
   that names delivery, figure and amount, with a test.
4. **Reproduce published examples.** An error in a source is written down, never copied.
5. **Small.** No drawing, no register client, no BDEW download.
6. A new version touches `Cargo.toml`, `python/Cargo.toml`, both lock files, `site/config.toml` and `CHANGELOG.md`.
7. Published text cites public sources only. The BDEW's guide and unpublished mixes stay out of the repository.

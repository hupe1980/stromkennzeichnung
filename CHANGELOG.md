# Changelog

## 0.1.0 (2026-12-28)

The first working version.

- `Portfolio::label` computes total, company sales, product and remaining mix and the German average, with CO₂,
  radioactive waste and countries of origin, from deliveries, purchases and guarantees of origin.
- `Label::unknown` names the mix that electricity of unknown origin was counted with, and its kWh.
- `Label::bill` picks the mixes for a customer's bill, that one included. `Label::tenants` computes a building with
  tenant electricity, `Label::register` gives the three figures of § 30 Abs. 5 HkRNDV.
- `Delivery::remainder` names the origin of all kWh that nothing else covers.
- Shares have one decimal and add up to exactly 100 %; the unrounded share stays readable.
- Products are one where their rounded shares do not differ.
- Input that does not add up is refused, by name and amount.
- Feature `serde`: input (`Case`) and label as JSON.
- Python package with types and the command `stromkennzeichnung`.
- Website in English and German.

## 0.0.1 (2026-12-28)

- The name, reserved on crates.io and PyPI; no function yet.

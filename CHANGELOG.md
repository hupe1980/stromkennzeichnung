# Changelog

## 0.2.1 (2027-01-01)

- Python: wheels for free-threaded CPython 3.14 and newer.
- Each GitHub release carries a bill of materials (CycloneDX).

## 0.2.0 (2027-01-01)

The label for gas and hydrogen (§ 42d EnWG), in force since this day.

- `gas::bill` computes the mix of one customer's bill from the kWh billed and the mix each contract promises;
  `gas::Mix::blend` makes a tariff such as 10 % biomethane and 90 % natural gas.
- `gas::Portfolio::label` computes the supplier's mix of a calendar year in Germany and in all member states, with CO₂, the six
  categories, blended hydrogen apart, and the kWh that guarantees of origin cover.
- JSON (`gas::Case`), Python (`stromkennzeichnung.gas`) and the command (`--gas`) do the same.
- Breaking: errors name the delivery as `Place` and sources by their JSON name; `Error::Share` and `Error::Co2` say how many
  decimals are allowed.
- Breaking: an electricity portfolio of a year before 2023 is refused: other rules applied.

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

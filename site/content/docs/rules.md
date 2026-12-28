+++
title = "The rules"
description = "Which mixes exist, how each figure is calculated and rounded, what goes on which bill, and what the register asks for."
weight = 30

[extra]
search_title = "§ 42 EnWG explained: the mixes of the German electricity label"
+++

The law is § 42 and § 42a EnWG and § 30 HkRNDV; [The label explained](@/docs/label.md) introduces it. Where it leaves
the method open, this package follows the BDEW's guide "Stromkennzeichnung", in the edition valid from the balancing
year 2025. The guide is a recommendation, not law.

## The mixes {#mixes}

| Mix | What it describes | Basis |
|---|---|---|
| Total (Gesamtenergieträgermix) | Everything delivered to end customers, without the EEG-supported share | § 42 Abs. 1 Nr. 1 EnWG |
| Company sales (Unternehmensverkaufsmix) | The same with the EEG-supported share, if no product differs | § 42 Abs. 3 Satz 2 EnWG |
| Product (Produktmix) | One product with a mix of its own | § 42 Abs. 3 Satz 1 EnWG |
| Remaining (verbleibender Energieträgermix) | What is left when all products are taken out | § 42 Abs. 3 Satz 1 EnWG |
| Tenants (Mieterstrommix) | One building: electricity from its roof and the rest of its supply | § 42a Abs. 5 EnWG |
| German average | Generation in Germany, for comparison | § 42 Abs. 2 EnWG |

Names do not make products: if all deliveries have the same shares, rounded as below, no product differs. A supplier
with one mix for everybody, a purely green one too, shows the company sales mix; it has no product mixes and no
remaining mix. Beside a product that does differ, products with equal shares each keep their own countries and CO₂.
Enter them as one to show them as one.

## The EEG-supported share {#eeg}

Every customer gets the EEG-supported share of Germany's generation, 50.9 % for 2025. It reduces every other source in
proportion (§ 42 Abs. 3a EnWG): a source with 60 % before has 60 % × (1 − 0.509) = 29.46 % after. CO₂ and waste shrink by
the same factor.

Tenant electricity supported under the EEG is exempt, in a building's mix and in the company sales mix
(§ 42a Abs. 5 EnWG). If 40 % comes from the roof, the EEG-supported share is
60 % × 0.509 = 30.54 %.

## Unknown origin {#unknown}

Electricity without a known source takes the ENTSO-E mix for Germany, adjusted for renewables (§ 42 Abs. 4 EnWG). That mix
still holds a small share of renewables, from guarantees nobody used. The label shows it under "renewable with a guarantee
of origin", although it has no country and does not count for the register.

Customers must be told what this mix is made of (§ 42 Abs. 4 Satz 3 EnWG), so that they can see whether renewables on a
label come from it ([Bundestag paper 17/6072](https://dserver.bundestag.de/btd/17/060/1706072.pdf), page 87). `bill`
therefore returns it last. `unknown()` returns it alone, with the kWh that were counted with it.

## Renewables need guarantees {#renewables}

Renewable electricity counts only with guarantees of origin cancelled in the register, as the EEG-supported share, or as
part of the unknown mix (§ 42 Abs. 5 EnWG). One guarantee is 1 MWh. The delivery is rounded up: 85,100 kWh need 86
guarantees, and the label counts 85,100 kWh. This holds for each delivery you enter; tariffs covered by guarantees alone
have the same shares, so enter them as one product to round only once. Every mix with guarantees names their countries,
by their share of the guarantees.

## CO₂ and radioactive waste {#environment}

CO₂ comes with each purchase, as one figure for its whole mix, and is averaged over the kWh. Waste is 0.0027 g per kWh of
nuclear electricity. The label shows whole g of CO₂, and waste with 4 decimals.

## Rounding {#rounding}

1. Everything is calculated exactly. Only the finished share is rounded.
2. Every share is rounded commercially to one decimal.
3. If the shares miss 100 %, all are rounded down, and the missing units go to those with the largest remainders. The
   EEG-supported share always keeps its commercial rounding, so all customers see the same one.

The BDEW allows whole percent or one decimal, and asks for one decimal as soon as a share is below 1 %; one decimal is
always right. The guide asks for shares that add up to 100 % and names no method; point 3 is this package's. `percent`
is the share to print, `exact` the unrounded one.

## An example, step by step {#example}

The label on the [home page](@/_index.md): 39,999,100 kWh went to customers of a green product, with 40,000 guarantees of
origin, and 60,000,000 kWh of unknown origin to all others.

| Figure | Calculation | Exact | Shown |
|---|---|---|---|
| Coal, remaining mix | 64.4 % × (1 − 0.509) | 31.6204 % | 31.6 % |
| Renewable with guarantees, green product | 100 % × (1 − 0.509) | 49.1 % | 49.1 % |
| CO₂, remaining mix | 775 g × (1 − 0.509) | 380.525 g | 381 g |
| CO₂, total mix | 60,000,000 × 775 g ÷ 99,999,100 | 465.0042 g | 465 g |
| Coal, total mix | 60,000,000 × 64.4 % ÷ 99,999,100 | 38.6403 % | 38.7 % |

Why 38.7 and not 38.6? Rounded commercially, the total mix is 2.2 + 38.6 + 16.4 + 1.6 + 41.1 = 99.9 %. So all shares are
rounded down, to 99.8 % together, and the two missing tenths go to the largest remainders: renewables (41.0795 %) and coal
(38.6403 %, just ahead of natural gas with 16.4401 %).

## What goes on which bill {#bills}

| Customer | Mixes | Call |
|---|---|---|
| Of a supplier without differing products | Total, company sales, German average | `bill(&[])` |
| With a product | Total, the product, remaining, German average | `bill(&["Ökostrom"])` |
| Without a product | Total, remaining, German average | `bill(&[])` |
| After a change of product | Total, both products, remaining, German average | `bill(&["A", "B"])` |
| With a product that is newer than the label's year | As without a product, and a sentence that says why | `bill(&[])` |
| Tenant with tenant electricity | Total, tenants, German average | `tenants(…)` |

With all of them goes the mix of unknown origin, if the supplier had any. The BDEW's guide does not list it.

## The register {#register}

Suppliers report three figures for the year before to the Umweltbundesamt by 1 July (§ 30 Abs. 5 HkRNDV):

| Figure | Field |
|---|---|
| Renewables with guarantees of origin in the total mix, as shown | `renewable_percent` |
| kWh delivered to end customers | `delivered_kwh` |
| kWh of renewables with cancelled guarantees, before the EEG-supported share is taken off | `guaranteed_kwh` |

The third divided by the second is not the first: the first also holds the renewables in electricity of unknown origin.

## How it is checked {#checks}

The tests reproduce the guide's examples on pages 14, 40, 49, 90, 92 and 93 and a supplier's published label with tenant
electricity. Random portfolios are recomputed in a second way, and every mix of each must add up to 100 %.

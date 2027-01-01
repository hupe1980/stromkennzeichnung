+++
title = "stromkennzeichnung"
template = "index.html"

[extra.text]
eyebrow = "Rust · Python · command line · open source"
headline = "The German electricity label,"
accent = "computed from what you delivered"
lede = "Suppliers in Germany must publish what their electricity is made of: the Stromkennzeichnung of § 42 EnWG. Enter what you delivered and where it was from. You get every mix the law asks for, with CO₂ and radioactive waste per kilowatt-hour, and shares that add up to 100 %. Gas and hydrogen (§ 42d EnWG) work the same way."
start = "Compute a label"
learn = "What is the label?"
label_title = "A label for 2025."
label_caption = "Of 99,999,100 kWh, 39,999,100 went to customers of a green product, with 40,000 Norwegian guarantees of origin; the origin of the rest is unknown."
label_legend = "German average: BDEW, 13.04.2026. Mix of unknown origin: example values."
label_link = "How these figures come about"
mixes = ["Total", "Ökostrom", "Remaining", "Germany"]
co2 = "CO₂ in g/kWh"
waste = "Radioactive waste in g/kWh"
steps = "From your data to the bill"
why = "What it takes off your hands"
faq = "Questions and answers"

# Computed by the example in README.md; a test compares them.
[extra.label]
mixes = [
  { co2 = "465", waste = "0.0001" },
  { co2 = "0", waste = "0.0000" },
  { co2 = "381", waste = "0.0000" },
  { co2 = "300", waste = "0.0000" },
]
sources = [
  { key = "nuclear", name = "Kernkraft", en = "nuclear", shares = ["2.2", "0.0", "1.8", "0.0"] },
  { key = "coal", name = "Kohle", en = "coal", shares = ["38.7", "0.0", "31.6", "22.3"] },
  { key = "natural_gas", name = "Erdgas", en = "natural gas", shares = ["16.4", "0.0", "13.5", "14.7"] },
  { key = "other_fossil", name = "Sonstige fossile Energieträger", en = "other fossil fuels", shares = ["1.6", "0.0", "1.3", "1.4"] },
  { key = "renewable", name = "Erneuerbare mit Herkunftsnachweis", en = "renewable, guaranteed", shares = ["41.1", "49.1", "0.9", "10.7"] },
  { key = "eeg", name = "Erneuerbare, EEG-gefördert", en = "renewable, EEG-supported", shares = ["", "50.9", "50.9", "50.9"] },
]

[[extra.steps]]
title = "Get the year's figures"
text = "The BDEW publishes the German average in April and gives registered suppliers the mix of unknown origin."

[[extra.steps]]
title = "Fill in a case"
text = "One JSON file: kWh delivered by product, purchases, cancelled guarantees of origin."
code = "uvx stromkennzeichnung --example case.json"

[[extra.steps]]
title = "Print the label"
text = "As a table or as JSON. If something does not add up, a message says what and by how much."
code = "uvx stromkennzeichnung case.json"

[[extra.steps]]
title = "Put it on every bill"
text = "From Rust or Python, ask which mixes a customer's bill must show."
code = "label.bill(\"Ökostrom\")"

[[extra.cards]]
title = "Every mix the law names"
text = "Total, company sales, each product, remaining, tenants with electricity from their roof, the German average, and the mix of unknown origin. Each cites its paragraph."

[[extra.cards]]
title = "Shares that add up to 100 %"
text = "By a stated method that never touches the EEG-supported share. The unrounded share stays readable."

[[extra.cards]]
title = "Mistakes are refused"
text = "One kilowatt-hour without origin, one guarantee too many, figures of the wrong year: the message names the delivery and the amount."

[[extra.cards]]
title = "Checked against the source"
text = "The tests reproduce the examples of the BDEW's guide, and recompute random portfolios a second way."

[[extra.cards]]
title = "The register's three figures"
text = "What the Umweltbundesamt asks for every year (§ 30 HkRNDV), ready to copy."

[[extra.cards]]
title = "Your data stay with you"
text = "It runs on your computer, opens no connection and keeps nothing."

[[extra.faq]]
q = "What is the German electricity label?"
a = "The Stromkennzeichnung tells customers which energy sources their supplier's electricity came from in a year, and its CO₂ and radioactive waste per kilowatt-hour. § 42 of the Energy Industry Act (EnWG) requires it on bills, in advertising and on the supplier's website."

[[extra.faq]]
q = "Who must publish an electricity label?"
a = "Everyone who sells electricity to end customers in Germany, including those who sell tenant electricity. The law names no minimum size. Only electricity that a building shares under § 42b EnWG needs none."

[[extra.faq]]
q = "When is the new label due?"
a = "By 1 July, with the figures of the year before (§ 42 Abs. 1 EnWG). The BDEW publishes the German average in April."

[[extra.faq]]
q = "Why does a green product not show 100 % renewable with guarantees of origin?"
a = "Because every customer gets the EEG-supported share of Germany's generation, 50.9 % for 2025, and it takes its part of every other source (§ 42 Abs. 3a EnWG). A product fully covered by guarantees shows 49.1 % renewable with guarantees and 50.9 % renewable supported under the EEG."

[[extra.faq]]
q = "What counts as electricity of unknown origin?"
a = "Electricity bought on the exchange, from own plants with the market premium, and any quantity without a known source. It counts with the ENTSO-E mix for Germany, adjusted for renewables (§ 42 Abs. 4 EnWG). The BDEW gives that mix to registered suppliers; this package does not contain it."

[[extra.faq]]
q = "Does it draw the chart the law asks for?"
a = "No. It gives you every figure ready to print; the design is yours. The law prescribes no form."

[[extra.faq]]
q = "Is there a label for gas and hydrogen?"
a = "Yes, since 1 January 2027 (§ 42d EnWG). Every bill shows what share of this customer's gas was renewable or low-carbon, and its CO₂; once a year the supplier shows the same for all its customers. This package computes both."

[[extra.faq]]
q = "How much CO₂ per kWh does natural gas have on a gas bill?"
a = "181.4 g per kWh as billed, from the standard values of the EBeV 2030. The common 201 g belongs to the net calorific value (Heizwert), while gas is billed by the gross calorific value (Brennwert)."

[[extra.faq]]
q = "Is this legal advice?"
a = "No. It calculates what the law and the BDEW's guide describe, and names the paragraph for each mix. Whether your data are right is up to you."
+++

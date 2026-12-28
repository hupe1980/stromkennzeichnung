# stromkennzeichnung

German electricity labelling (Stromkennzeichnung, § 42 EnWG) for Rust and Python.

> Experimental: pre-1.0, the API can change.

Every electricity supplier in Germany publishes what its electricity is made of: on the
bill, in advertising and on its website, from 1 July with the figures of the year before.
The label shows the shares of each energy source, the CO₂ emissions and the radioactive
waste per kilowatt-hour, next to the German average.

The goal of this crate is that calculation, from the quantities a supplier bought and
delivered:

- The total mix, the mix of each product, and the mix that remains for everyone else.
- The share of electricity supported under the EEG, applied as § 42(3a) requires.
- Electricity of unknown origin, filled with the adjusted ENTSO-E mix.
- CO₂ and radioactive waste per kilowatt-hour, and rounded shares that add up to 100 %.

Each figure names the paragraph it follows from.

This release reserves the name; it holds none of this yet.

This is not legal advice: the Energiewirtschaftsgesetz and the authorities decide.

Dual-licensed under MIT or Apache-2.0.

"""The label for gas and hydrogen (Gas- und Wasserstoffkennzeichnung, § 42d EnWG)."""

from __future__ import annotations

import os
from collections.abc import Iterable, Mapping, Sequence
from decimal import Decimal
from pathlib import Path
from typing import Literal, NotRequired, TypedDict

from ._native import BlendedHydrogen, LabelError, bill_gas, read_gas
from ._native import GasLabel as Label
from ._native import GasLabelMix as LabelMix
from ._native import GasShare as Share
from ._plain import dumps

__all__ = [
    "Blend",
    "BlendedHydrogen",
    "Delivery",
    "Exchange",
    "Guarantees",
    "Label",
    "LabelError",
    "LabelMix",
    "Mix",
    "Part",
    "Portfolio",
    "Purchase",
    "Reference",
    "Share",
    "Source",
    "bill",
    "label",
    "load",
]

Source = Literal[
    "renewable_gas",
    "low_carbon_gas",
    "other_gas",
    "renewable_hydrogen",
    "low_carbon_hydrogen",
    "other_hydrogen",
]
"""A category of § 42d Abs. 2 EnWG."""


class Mix(TypedDict):
    """Shares in % of the energy that add up to exactly 100, and CO₂ in g/kWh. At most eight decimals."""

    shares: Mapping[Source, Decimal | float | str]
    co2: Decimal | float | str


class Part(TypedDict):
    """A part of a blend."""

    percent: Decimal | float | str
    of: Mix | Blend


class Blend(TypedDict):
    """A tariff made of several mixes, such as 10 % biomethane and 90 % natural gas."""

    blend: Sequence[Part]


class Exchange(TypedDict):
    """The figures of a gas exchange or of a supplier outside the European Union; they need no guarantees."""

    exchange: Mix | Blend


# "residual": without proof of origin, it takes the residual mix.
# Without "kwh": the kWh that neither a guarantee nor another purchase covers.
Purchase = TypedDict(
    "Purchase", {"kwh": NotRequired[int], "from": Mix | Blend | Exchange | Literal["residual"]}
)


class Guarantees(TypedDict):
    """Cancelled guarantees of origin, one per MWh, and the CO₂ of this gas in g/kWh."""

    source: Source
    mwh: int
    co2: Decimal | float | str


class Delivery(TypedDict):
    """Delivered kWh from gas or from hydrogen networks, and their origin.

    `hydrogen_limit` is the share of hydrogen in % that the gas network may carry.
    Guarantees for hydrogen need it.
    """

    network: Literal["gas", "hydrogen"]
    kwh: int
    guarantees: NotRequired[Sequence[Guarantees]]
    hydrogen_limit: NotRequired[Decimal | float | str | None]
    purchases: NotRequired[Sequence[Purchase]]


class Portfolio(TypedDict):
    """What end customers got in a calendar year: in Germany by tariff, in other member states by state."""

    year: int
    products: Mapping[str, Delivery]
    abroad: NotRequired[Mapping[str, Delivery]]


class Reference(TypedDict):
    """The residual mix, and whether renewable and low-carbon shares need guarantees of origin.

    They do ("required") once the Umweltbundesamt's register for gas is running
    or it has named another system.
    """

    year: int
    source: str
    evidence: Literal["required", "not_yet"]
    gas: NotRequired[Mix | Blend | None]
    hydrogen: NotRequired[Mix | Blend | None]


def label(portfolio: Portfolio, reference: Reference) -> Label:
    """The supplier's label for the year. Raises LabelError for whatever does not add up."""
    return read_gas(dumps({"reference": reference, "portfolio": portfolio}), False)


def bill(parts: Iterable[tuple[int, Mix | Blend]]) -> LabelMix:
    """The mix of one customer's bill: the kWh billed, each with the mix its contract promises."""
    return bill_gas(dumps({"bill": list(parts)}))


def load(path: str | os.PathLike[str]) -> Label:
    """The label of a JSON file that holds {"reference": ..., "portfolio": ...}."""
    # Editors on Windows may put a byte order mark first.
    return read_gas(Path(path).read_text(encoding="utf-8-sig"), True)

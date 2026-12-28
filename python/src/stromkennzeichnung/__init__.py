"""German electricity label (§ 42 EnWG): energy mixes, CO₂ and radioactive waste per kWh."""

from __future__ import annotations

import json
import os
from collections.abc import Mapping, Sequence
from decimal import Decimal
from operator import index
from pathlib import Path
from typing import Literal, NotRequired, SupportsIndex, TypedDict

from ._native import CountryShare, Label, LabelError, LabelMix, Register, Share, read

__all__ = [
    "CountryShare",
    "Delivery",
    "Label",
    "LabelError",
    "LabelMix",
    "Mix",
    "Portfolio",
    "Purchase",
    "Reference",
    "Register",
    "Share",
    "Source",
    "label",
    "load",
]

Source = Literal["nuclear", "coal", "natural_gas", "other_fossil", "tenant_eeg", "renewable", "eeg"]
"""An energy source of § 42 Abs. 1 Nr. 1 and Abs. 3 EnWG."""


class Mix(TypedDict):
    """An energy mix: shares in % that add up to exactly 100, and CO₂ in g/kWh. At most four decimals."""

    shares: Mapping[Source, Decimal | float | str]
    co2: Decimal | float | str


# "unknown": bought on the exchange, or from an own plant with the market premium.
# Without "kwh": the kWh that neither a guarantee nor another purchase covers.
Purchase = TypedDict("Purchase", {"kwh": NotRequired[int], "from": Mix | Literal["unknown"]})


class Delivery(TypedDict):
    """Delivered kWh, and their origin: guarantees by country in MWh, and purchases for all other kWh."""

    kwh: int
    guarantees: NotRequired[Mapping[str, int]]
    purchases: NotRequired[Sequence[Purchase]]


class Portfolio(TypedDict):
    """What a supplier delivered to end customers in a year."""

    year: int
    rest: NotRequired[Delivery | None]
    products: NotRequired[Mapping[str, Delivery]]
    tenant_kwh: NotRequired[int]


class Reference(TypedDict):
    """The year's published figures: the German average, and the mix of electricity of unknown origin."""

    year: int
    source: str
    german: Mix
    unknown: Mix


def label(portfolio: Portfolio, reference: Reference) -> Label:
    """The label for the year. Raises LabelError for whatever does not add up."""
    case = {"reference": reference, "portfolio": portfolio}
    return read(json.dumps(case, default=_text), False)


def load(path: str | os.PathLike[str]) -> Label:
    """The label of a JSON file that holds {"reference": ..., "portfolio": ...}."""
    # Editors on Windows may put a byte order mark first.
    return read(Path(path).read_text(encoding="utf-8-sig"), True)


def _text(value: object) -> object:
    if isinstance(value, Decimal):
        whole = value.is_finite() and value == value.to_integral_value()
        return int(value) if whole else str(value)
    if isinstance(value, Mapping):
        return dict(value)
    if isinstance(value, SupportsIndex):  # whole numbers of numpy and others
        return index(value)
    raise TypeError(f"{value!r} is not a number, text, list or dictionary")

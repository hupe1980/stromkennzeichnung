"""Input as JSON text."""

from __future__ import annotations

import json
from collections.abc import Mapping
from decimal import Decimal
from operator import index
from typing import SupportsIndex


def dumps(data: object) -> str:
    """JSON with decimals as text, so that no digit is lost."""
    return json.dumps(data, default=_plain)


def _plain(value: object) -> object:
    if isinstance(value, Decimal):
        whole = value.is_finite() and value == value.to_integral_value()
        return int(value) if whole else str(value)
    if isinstance(value, Mapping):
        return dict(value)
    if isinstance(value, SupportsIndex):  # whole numbers of numpy and others
        return index(value)
    raise TypeError(f"{value!r} is not a number, text, list or dictionary")

from decimal import Decimal
from typing import Any, Literal, final

from . import Source
from .gas import Source as GasSource

__all__ = [
    "BlendedHydrogen",
    "CountryShare",
    "GasLabel",
    "GasLabelMix",
    "GasShare",
    "Label",
    "LabelError",
    "LabelMix",
    "Register",
    "Share",
    "bill_gas",
    "read",
    "read_gas",
]

class LabelError(ValueError):
    """Why there is no label: the message names the delivery, the figure and the amount."""

@final
class Share:
    """A source's share of a mix, in %."""

    @property
    def source(self) -> Source:
        """The source: "coal", "eeg", ..."""
    @property
    def name(self) -> str:
        """The statute's German name."""
    @property
    def percent(self) -> Decimal:
        """What the label shows, with one decimal. The shares of a mix add up to exactly 100."""
    @property
    def exact(self) -> Decimal:
        """Not rounded, to 26 decimals."""
    def __eq__(self, other: object, /) -> bool: ...
    def __ne__(self, other: object, /) -> bool: ...

@final
class CountryShare:
    """A country's share of the cancelled guarantees of origin."""

    @property
    def country(self) -> str:
        """Two letters: "NO"."""
    @property
    def percent(self) -> Decimal:
        """What the label shows, in % with one decimal."""
    def __eq__(self, other: object, /) -> bool: ...
    def __ne__(self, other: object, /) -> bool: ...

@final
class LabelMix:
    """One mix of a label, ready to print."""

    @property
    def kind(self) -> Literal["total", "sales", "product", "remaining", "tenants", "german", "unknown"]:
        """What the mix describes."""
    @property
    def name(self) -> str:
        """The heading: a product's name, or the German name of the kind of mix."""
    @property
    def product(self) -> str | None:
        """The product it describes, or that a building is supplied from."""
    @property
    def kwh(self) -> int | None:
        """The kWh it describes; None for the German average."""
    @property
    def shares(self) -> tuple[Share, ...]:
        """The shares in the statute's order, zeros included."""
    def share(self, source: Source) -> Share | None:
        """The share of one source, or None if the mix cannot have it."""
    @property
    def co2(self) -> Decimal:
        """CO₂ in whole g/kWh."""
    @property
    def waste(self) -> Decimal:
        """Radioactive waste in g/kWh, four decimals."""
    @property
    def countries(self) -> tuple[CountryShare, ...]:
        """The countries of the cancelled guarantees of origin; must be printed (§ 42 Abs. 1 Nr. 3 EnWG)."""
    @property
    def basis(self) -> str:
        """The paragraph that asks for the mix."""
    def __eq__(self, other: object, /) -> bool: ...
    def __ne__(self, other: object, /) -> bool: ...

@final
class Register:
    """The figures for the register of guarantees of origin at the UBA (§ 30 Abs. 5 HkRNDV)."""

    @property
    def year(self) -> int:
        """The year of the deliveries."""
    @property
    def renewable_percent(self) -> Decimal:
        """Renewables with guarantees of origin in the total mix as the label shows them, in %."""
    @property
    def delivered_kwh(self) -> int:
        """kWh delivered to end customers."""
    @property
    def guaranteed_kwh(self) -> int:
        """kWh of renewables with cancelled guarantees."""
    def __eq__(self, other: object, /) -> bool: ...
    def __ne__(self, other: object, /) -> bool: ...

@final
class Label:
    """A supplier's electricity label for a year. `print` shows it as a table."""

    @property
    def year(self) -> int:
        """The year of the deliveries."""
    @property
    def source(self) -> str:
        """Where the reference figures are from."""
    @property
    def total(self) -> LabelMix:
        """Everything delivered, without the EEG-supported share."""
    @property
    def sales(self) -> LabelMix | None:
        """Everything delivered, with the EEG-supported share; None if products differ."""
    @property
    def products(self) -> tuple[LabelMix, ...]:
        """The products in the order given; empty if none differs."""
    def product(self, name: str) -> LabelMix | None:
        """One product, or None if there is none of its own mix by that name."""
    @property
    def remaining(self) -> LabelMix | None:
        """What is left when all products are taken out; None if none differs or nothing is left."""
    @property
    def german(self) -> LabelMix:
        """The average of the generation in Germany."""
    @property
    def unknown(self) -> LabelMix | None:
        """The mix that electricity of unknown origin was counted with, with its kWh, or None."""
    @property
    def register(self) -> Register:
        """The figures for the register of guarantees of origin."""
    def bill(self, *products: str) -> list[LabelMix]:
        """The mixes a customer's bill shows, for the products bought: none, one, or several."""
    def tenants(self, *, tenant_kwh: int, rest_kwh: int, product: str | None = None) -> LabelMix:
        """The mix of a building with tenant electricity (§ 42a Abs. 5 EnWG)."""
    def to_json(self) -> str:
        """The label as JSON text, decimals as strings."""
    def to_dict(self) -> dict[str, Any]:
        """The same as a dictionary."""
    def __eq__(self, other: object, /) -> bool: ...
    def __ne__(self, other: object, /) -> bool: ...

def read(text: str, file: bool) -> Label:
    """The label of a case as JSON text. `file` keeps line and column in messages."""

@final
class GasShare:
    """A source's share of a mix of gas and hydrogen, in %."""

    @property
    def source(self) -> GasSource:
        """The source: "renewable_gas", "other_gas", ..."""
    @property
    def name(self) -> str:
        """The statute's German name."""
    @property
    def percent(self) -> Decimal:
        """What the label shows, with one decimal. The shares of a mix add up to exactly 100."""
    @property
    def exact(self) -> Decimal:
        """Not rounded, to 26 decimals."""
    def __eq__(self, other: object, /) -> bool: ...
    def __ne__(self, other: object, /) -> bool: ...

@final
class BlendedHydrogen:
    """The hydrogen blended into gas, in % of what came from gas networks."""

    @property
    def percent(self) -> Decimal:
        """All of it."""
    @property
    def renewable_percent(self) -> Decimal:
        """Hydrogen from renewable sources."""
    @property
    def low_carbon_percent(self) -> Decimal:
        """Low-carbon hydrogen."""
    def __eq__(self, other: object, /) -> bool: ...
    def __ne__(self, other: object, /) -> bool: ...

@final
class GasLabelMix:
    """One mix of the label for gas and hydrogen, ready to print."""

    @property
    def kind(self) -> Literal["germany", "all_states", "product", "bill"]:
        """What the mix describes."""
    @property
    def name(self) -> str:
        """The heading: a product's name, or the German name of the kind of mix."""
    @property
    def kwh(self) -> int:
        """The kWh it describes."""
    @property
    def shares(self) -> tuple[GasShare, ...]:
        """All six shares in the statute's order, zeros included."""
    def share(self, source: GasSource) -> GasShare:
        """The share of one source."""
    @property
    def co2(self) -> Decimal:
        """CO₂ in whole g/kWh."""
    @property
    def hydrogen(self) -> BlendedHydrogen | None:
        """The hydrogen blended into the gas, which must be named apart; None if there is none."""
    @property
    def basis(self) -> str:
        """The sentence that asks for the mix."""
    def __eq__(self, other: object, /) -> bool: ...
    def __ne__(self, other: object, /) -> bool: ...

@final
class GasLabel:
    """A supplier's label for gas and hydrogen for a year. `print` shows it as a table."""

    @property
    def year(self) -> int:
        """The year of the deliveries."""
    @property
    def source(self) -> str:
        """Where the residual mix is from."""
    @property
    def germany(self) -> GasLabelMix:
        """The supplier's mix in Germany."""
    @property
    def all_states(self) -> GasLabelMix | None:
        """The supplier's mix in all member states where it is active; None if that is Germany alone."""
    @property
    def products(self) -> tuple[GasLabelMix, ...]:
        """The tariffs over the year, in the order given. A bill shows `gas.bill` instead."""
    @property
    def guaranteed(self) -> dict[GasSource, int]:
        """kWh in Germany that guarantees of origin cover, by source."""
    def to_json(self) -> str:
        """The label as JSON text, decimals as strings."""
    def to_dict(self) -> dict[str, Any]:
        """The same as a dictionary."""
    def __eq__(self, other: object, /) -> bool: ...
    def __ne__(self, other: object, /) -> bool: ...

def read_gas(text: str, file: bool) -> GasLabel:
    """The label of a case for gas and hydrogen as JSON text. `file` keeps line and column in messages."""

def bill_gas(text: str) -> GasLabelMix:
    """The mix of a bill as JSON text: {"bill": [[kwh, mix], ...]}."""

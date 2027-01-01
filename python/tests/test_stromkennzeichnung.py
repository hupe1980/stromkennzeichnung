"""The package against the crate's own example, its refusals, the command and the documentation."""

from __future__ import annotations

import copy
import json
import re
import subprocess
import sys
import sysconfig
from decimal import Decimal
from importlib.util import find_spec
from pathlib import Path
from typing import Any

import pytest

import stromkennzeichnung as sk

ROOT = Path(__file__).resolve().parents[2]
CASE = ROOT / "examples" / "case.json"
GAS = ROOT / "examples" / "gas.json"


@pytest.fixture
def case() -> dict[str, Any]:
    data: dict[str, Any] = json.loads(CASE.read_text(encoding="utf-8"))
    return data


def test_a_label(case: dict[str, Any]) -> None:
    label = sk.label(case["portfolio"], case["reference"])
    assert (label.year, label.source) == (2025, case["reference"]["source"])
    assert label.sales is None
    assert label == sk.load(CASE) == sk.load(str(CASE))

    green = label.product("Ökostrom")
    assert green is not None and green is label.products[0]
    assert (green.kind, green.name, green.product, green.kwh) == (
        "product",
        "Ökostrom",
        "Ökostrom",
        39_999_100,
    )
    assert [(c.country, str(c.percent)) for c in green.countries] == [("AT", "25.0"), ("NO", "75.0")]
    assert (str(green.co2), str(green.waste), green.basis) == ("0", "0.0000", "§ 42 Abs. 3 Satz 1 EnWG")

    unknown = label.unknown
    assert unknown is not None and unknown is label.unknown
    assert (unknown.kind, unknown.kwh, unknown.basis) == ("unknown", 40_000_000, "§ 42 Abs. 4 Satz 3 EnWG")

    for mix in (label.total, green, label.remaining, label.german, unknown):
        assert mix is not None
        assert sum(share.percent for share in mix.shares) == 100
    eeg = green.share("eeg")
    assert eeg is not None
    assert (eeg.source, eeg.name) == ("eeg", "Erneuerbare Energien, gefördert nach dem EEG")
    assert eeg.percent == eeg.exact == Decimal("50.9")
    assert type(eeg.percent) is Decimal and str(eeg.percent) == "50.9"
    assert label.total.share("eeg") is None
    with pytest.raises(ValueError, match="no source"):
        green.share("wind")  # type: ignore[arg-type]

    register = label.register
    assert (register.year, register.delivered_kwh, register.guaranteed_kwh) == (2025, 100_119_100, 39_999_100)
    assert register.renewable_percent == label.total.share("renewable").percent  # type: ignore[union-attr]


def test_what_a_bill_shows(case: dict[str, Any]) -> None:
    label = sk.label(case["portfolio"], case["reference"])
    assert [mix.kind for mix in label.bill()] == ["total", "remaining", "german", "unknown"]
    assert label.bill("Ökostrom") == [
        label.total,
        label.products[0],
        label.remaining,
        label.german,
        label.unknown,
    ]
    with pytest.raises(sk.LabelError, match='the label has no product "Öko"'):
        label.bill("Öko")

    del case["portfolio"]["products"]
    one_mix = sk.label(case["portfolio"], case["reference"])
    assert one_mix.bill() == [one_mix.total, one_mix.sales, one_mix.german, one_mix.unknown]


def test_a_building_with_tenant_electricity(case: dict[str, Any]) -> None:
    label = sk.label(case["portfolio"], case["reference"])
    mix = label.tenants(tenant_kwh=40_000, rest_kwh=60_000, product="Ökostrom")
    assert (mix.kind, mix.name, mix.product) == ("tenants", "Mieterstrommix", "Ökostrom")
    assert [(s.source, s.exact) for s in mix.shares if s.exact] == [
        ("tenant_eeg", Decimal(40)),
        ("renewable", Decimal("29.46")),
        ("eeg", Decimal("30.54")),
    ]
    with pytest.raises(sk.LabelError, match="120001 kWh"):
        label.tenants(tenant_kwh=120_001, rest_kwh=0)
    with pytest.raises(sk.LabelError, match="only 39999100 kWh were delivered"):
        label.tenants(tenant_kwh=0, rest_kwh=40_000_000, product="Ökostrom")
    with pytest.raises(OverflowError):
        label.tenants(tenant_kwh=-1, rest_kwh=0)


def test_numbers_may_be_float_decimal_or_text(case: dict[str, Any]) -> None:
    label = sk.label(case["portfolio"], case["reference"])
    for kind in (str, lambda number: Decimal(str(number))):
        other = copy.deepcopy(case)
        for mix in (other["reference"]["german"], other["reference"]["unknown"]):
            mix["shares"] = {source: kind(share) for source, share in mix["shares"].items()}
            mix["co2"] = kind(mix["co2"])
        assert sk.label(other["portfolio"], other["reference"]) == label


def test_a_purchase_without_kwh_is_the_remainder(case: dict[str, Any]) -> None:
    label = sk.label(case["portfolio"], case["reference"])
    case["portfolio"]["rest"]["purchases"][1]["kwh"] = 40_000_000
    assert sk.label(case["portfolio"], case["reference"]) == label


class Whole:
    """A whole number that is no int, as numpy has them."""

    def __init__(self, value: int) -> None:
        self.value = value

    def __index__(self) -> int:
        return self.value


@pytest.mark.parametrize("kind", [Decimal, Whole])
def test_quantities_may_be_any_whole_number(case: dict[str, Any], kind: Any) -> None:
    label = sk.label(case["portfolio"], case["reference"])
    case["portfolio"]["rest"]["kwh"] = kind(60_000_000)
    assert sk.label(case["portfolio"], case["reference"]) == label


@pytest.mark.parametrize(
    ("change", "message"),
    [
        (
            lambda p: p["rest"]["purchases"][1].update(kwh=39_999_999),
            "the rest: 60000000 kWh delivered, 0 kWh covered by guarantees and 59999999 kWh by purchases: "
            "1 kWh without origin",
        ),
        (
            lambda p: p["products"]["Ökostrom"].update(guarantee={}),
            "portfolio.products.Ökostrom.guarantee: unknown field `guarantee`, "
            "expected one of `kwh`, `guarantees`, `purchases`",
        ),
        (
            lambda p: p["rest"]["purchases"][0]["from"].update(shares={"coal": 99}),
            "portfolio.rest.purchases[0].from: the shares of a mix add up to 99 %, not 100 %",
        ),
        (
            lambda p: p["rest"].update(kwh=True),
            "portfolio.rest.kwh: invalid type: boolean `true`, expected u64",
        ),
        (
            lambda p: p.update(year=2024),
            "the portfolio is of 2024, the reference figures are of 2025",
        ),
    ],
)
def test_refusals_name_the_place(case: dict[str, Any], change: Any, message: str) -> None:
    change(case["portfolio"])
    with pytest.raises(sk.LabelError) as refusal:
        sk.label(case["portfolio"], case["reference"])
    assert str(refusal.value) == message


@pytest.mark.parametrize("number", [float("nan"), float("inf"), Decimal("NaN"), 0.1 + 0.2, 10**30])
def test_numbers_that_are_no_shares(case: dict[str, Any], number: object) -> None:
    case["reference"]["unknown"]["co2"] = number
    with pytest.raises(sk.LabelError):
        sk.label(case["portfolio"], case["reference"])


def test_the_same_as_plain_data(case: dict[str, Any]) -> None:
    label = sk.label(case["portfolio"], case["reference"])
    data = label.to_dict()
    assert json.loads(label.to_json()) == json.loads(json.dumps(data)) == data
    assert data["products"][0]["shares"][-1]["percent"] == "50.9"
    assert [mix["kind"] for mix in (data["total"], data["remaining"])] == ["total", "remaining"]


def run(*args: str) -> subprocess.CompletedProcess[str]:
    command = [sys.executable, "-m", "stromkennzeichnung", *args]
    return subprocess.run(command, capture_output=True, encoding="utf-8", check=False)


def test_the_command(tmp_path: Path) -> None:
    file = tmp_path / "case.json"
    example = run("--example", str(file))
    assert (example.returncode, example.stdout, example.stderr) == (0, "", "")
    assert file.read_bytes() == CASE.read_bytes()
    again = run("--example", str(file))
    assert again.returncode == 1 and "exists" in again.stderr

    text = CASE.read_text(encoding="utf-8")
    file.write_text(text, encoding="utf-8-sig")  # with the byte order mark some editors write
    label = sk.load(CASE)
    table = run(str(file))
    assert (table.returncode, table.stdout, table.stderr) == (0, str(label), "")
    assert json.loads(run(str(file), "--json").stdout) == label.to_dict()

    file.write_text(text.replace('{"from"', '{"kwh": 39999999, "from"'), encoding="utf-8")
    refused = run(str(file))
    assert (refused.returncode, refused.stdout) == (1, "")
    assert refused.stderr.startswith("stromkennzeichnung: the rest: 60000000 kWh delivered")
    assert refused.stderr.count("\n") == 1

    file.write_text("{\n  !", encoding="utf-8")
    assert run(str(file)).stderr == "stromkennzeichnung: key must be a string at line 2 column 3\n"
    assert run(str(tmp_path / "none.json")).returncode == 1

    gas = tmp_path / "gas.json"
    assert run("--gas", "--example", str(gas)).returncode == 0
    assert gas.read_bytes() == GAS.read_bytes()
    assert run("--gas", str(gas)).stdout == str(sk.gas.load(GAS))
    assert run(str(gas)).returncode == 1  # no electricity
    assert run().returncode == run("--example").returncode == 2


def test_bills_do_not_copy(case: dict[str, Any]) -> None:
    label = sk.label(case["portfolio"], case["reference"])
    assert label.bill("Ökostrom")[1] is label.bill("Ökostrom")[1]


def test_gas_and_hydrogen() -> None:
    case = json.loads(GAS.read_text(encoding="utf-8"))
    label = sk.gas.label(case["portfolio"], case["reference"])
    assert label == sk.gas.load(GAS) and (label.year, label.source) == (2026, case["reference"]["source"])
    assert [mix.name for mix in label.products] == ["Erdgas", "Biogas 10", "Wasserstoff"]
    germany, every = label.germany, label.all_states
    assert every is not None and (germany.kind, every.kind) == ("germany", "all_states")
    assert sum(share.percent for share in germany.shares) == 100
    assert label.guaranteed == {"renewable_gas": 10_000_000, "renewable_hydrogen": 31_000_000}
    assert germany.hydrogen is not None and str(germany.hydrogen.percent) == "0.1"
    assert label.products[2].hydrogen is None
    assert label.to_dict()["germany"]["basis"] == germany.basis == "§ 42d Abs. 1 Satz 2 Nr. 1 EnWG"

    del case["portfolio"]["products"]["Wasserstoff"]["network"]
    with pytest.raises(sk.LabelError, match=r"^portfolio\.products\.Wasserstoff: missing field `network`$"):
        sk.gas.label(case["portfolio"], case["reference"])


def test_free_threaded_python_stays_free_threaded() -> None:
    if sysconfig.get_config_var("Py_GIL_DISABLED"):
        assert not getattr(sys, "_is_gil_enabled")()  # noqa: B009 (unknown to the types of 3.11)


def test_a_gas_bill() -> None:
    biomethane: sk.gas.Mix = {"shares": {"renewable_gas": 100}, "co2": 0}
    natural_gas: sk.gas.Mix = {"shares": {"other_gas": 100}, "co2": Decimal("181.4")}
    tariff: sk.gas.Blend = {"blend": [{"percent": 10, "of": biomethane}, {"percent": 90, "of": natural_gas}]}
    bill = sk.gas.bill([(3_000, natural_gas), (9_000, tariff)])
    assert (bill.kind, bill.kwh, str(bill.co2)) == ("bill", 12_000, "168")
    share = bill.share("renewable_gas")
    assert (str(share.percent), share.name) == ("7.5", "Gas aus erneuerbaren Quellen")
    with pytest.raises(ValueError, match="no source"):
        bill.share("coal")  # type: ignore[arg-type]
    with pytest.raises(sk.LabelError, match="a bill without gas or hydrogen"):
        sk.gas.bill([])


PAGES = [
    "python/README.md",
    "site/content/docs/python.md",
    "site/content/docs/python.de.md",
    "site/content/docs/gas.md",
    "site/content/docs/gas.de.md",
]


def code(page: str) -> list[str]:
    blocks = re.findall(r"^```python\n(.*?)^```$", (ROOT / page).read_text(encoding="utf-8"), re.S | re.M)
    assert blocks
    return blocks


@pytest.mark.parametrize("page", PAGES)
def test_the_documentation_runs(page: str, tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    (tmp_path / "case.json").write_text(CASE.read_text(encoding="utf-8"), encoding="utf-8")
    monkeypatch.chdir(tmp_path)
    names: dict[str, Any] = {}
    for block in code(page):
        exec(compile(block, page, "exec"), names)


@pytest.mark.skipif(find_spec("mypy") is None, reason="the runners that test the wheels have no mypy")
@pytest.mark.parametrize("page", PAGES)
def test_a_type_checker_accepts_the_documentation(page: str, tmp_path: Path) -> None:
    example = tmp_path / "example.py"
    example.write_text("\n".join(code(page)), encoding="utf-8")
    checked = subprocess.run(
        [sys.executable, "-m", "mypy", "--strict", str(example)], capture_output=True, text=True, check=False
    )
    assert checked.returncode == 0, checked.stdout + checked.stderr


def test_copies_are_equal() -> None:
    package = ROOT / "python"
    assert (package / "src/stromkennzeichnung/example.json").read_bytes() == CASE.read_bytes()
    assert (package / "src/stromkennzeichnung/gas.json").read_bytes() == GAS.read_bytes()
    for name in ("LICENSE-MIT", "LICENSE-APACHE"):
        assert (package / name).read_bytes() == (ROOT / name).read_bytes()
    versions = [
        re.search(r'^version = "(.*)"$', (path / "Cargo.toml").read_text(encoding="utf-8"), re.M)
        for path in (ROOT, package)
    ]
    assert versions[0] and versions[1] and versions[0][1] == versions[1][1]

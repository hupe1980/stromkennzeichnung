"""What the wheels and the sdist in $STROMKENNZEICHNUNG_DIST hold: the package, nothing else.

Skipped unless STROMKENNZEICHNUNG_DIST names a directory of
distributions; it imports nothing of the package, so it runs where a wheel cannot.
"""

from __future__ import annotations

import os
import re
import tarfile
import zipfile
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
DIST = os.environ.get("STROMKENNZEICHNUNG_DIST")
pytestmark = pytest.mark.skipif(not DIST, reason="STROMKENNZEICHNUNG_DIST names no distributions")

PACKAGE = {
    f"stromkennzeichnung/{name}"
    for name in (
        "__init__.py",
        "__main__.py",
        "_native.pyi",
        "_plain.py",
        "example.json",
        "gas.json",
        "gas.py",
        "py.typed",
    )
}
LICENSES = ("LICENSE-MIT", "LICENSE-APACHE")
PRIVATE = re.compile(
    r"(^|/)(\.git|\.specify|\.venv|\.hypothesis|specs|concepts|target|__pycache__)/"
    r"|(^|/)(FEEDBACK_[^/]*|\.env[^/]*)$|\.(pyc|whl|dylib)$"
)


def files(suffix: str) -> list[Path]:
    found = sorted(Path(DIST or ".").glob(f"*{suffix}"))
    assert found, f"no {suffix} in {DIST}"
    return found


def test_wheels_are_for_python_from_3_11_and_free_threaded_from_3_14() -> None:
    for wheel in files(".whl"):
        tag = "-".join(wheel.stem.split("-")[-3:-1])
        assert tag in ("cp311-abi3", "cp314-cp314t", "cp315-abi3.abi3t"), wheel.name


def test_wheels_hold_the_package_one_extension_and_the_licenses() -> None:
    for wheel in files(".whl"):
        with zipfile.ZipFile(wheel) as archive:
            names = set(archive.namelist())
            info = next(n.split("/")[0] for n in names if n.endswith(".dist-info/METADATA"))
            extensions = {
                n for n in names if re.fullmatch(r"stromkennzeichnung/_native(\.[\w.-]+)?\.(so|pyd)", n)
            }
            assert len(extensions) == 1, (wheel.name, extensions)
            sboms = {n for n in names if n.startswith(f"{info}/sboms/")}
            licenses = {f"{info}/licenses/{name}" for name in LICENSES}
            meta = {f"{info}/{name}" for name in ("METADATA", "WHEEL", "RECORD", "entry_points.txt")}
            # auditwheel grafts the GCC runtime into a musl wheel: Rust unwinds through it.
            grafted = {n for n in names if re.fullmatch(r"stromkennzeichnung\.libs/libgcc_s-\w+\.so\.1", n)}
            assert "musllinux" in wheel.name or not grafted, wheel.name
            assert names == PACKAGE | extensions | sboms | licenses | meta | grafted, wheel.name
            for name in LICENSES:
                assert archive.read(f"{info}/licenses/{name}") == (ROOT / name).read_bytes()


def test_the_sdist_holds_the_sources_as_checked_in_and_nothing_private() -> None:
    (sdist,) = files(".tar.gz")
    with tarfile.open(sdist) as archive:
        members = {m.name.partition("/")[2]: m for m in archive.getmembers() if m.isfile()}
        for name in members:
            assert not PRIVATE.search(name), name
            assert not name.endswith((".so", ".pyd")), name
        for name in (
            "Cargo.toml",
            "src/lib.rs",
            "python/Cargo.toml",
            "python/Cargo.lock",
            "python/rust/lib.rs",
            "python/LICENSE-MIT",
            "python/LICENSE-APACHE",
        ):
            data = archive.extractfile(members[name])
            assert data is not None and data.read() == (ROOT / name).read_bytes(), name
        for name in PACKAGE:
            assert f"src/{name}" in members, name

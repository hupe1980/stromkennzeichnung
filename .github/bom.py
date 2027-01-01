#!/usr/bin/env python3
"""Write a release's bill of materials (CycloneDX 1.6).

usage: bom.py <out.cdx.json> <shipped file>...

`cargo cyclonedx` lists the crates in python/Cargo.lock. This adds what only the build knows, the shipped files with their
SHA-512 (the property names are those of BSI TR-03183-2), states the scope, and removes the build machine's paths.
"""

import hashlib
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
REPOSITORY = "https://github.com/hupe1980/stromkennzeichnung"
SCOPE = (
    "Every crate resolved from python/Cargo.lock for all targets, build dependencies included, development dependencies "
    "not. The Rust crate alone uses fewer of them. Not listed: the Rust standard library, the C runtime (musl wheels "
    "bundle libgcc_s) and Python. Known vulnerabilities are not part of this document."
)


def shipped(path: Path) -> dict[str, object]:
    """A file of the release: a crate, a wheel or an sdist, all of them archives."""
    return {
        "type": "file",
        "bom-ref": f"file:{path.name}",
        "name": path.name,
        "hashes": [{"alg": "SHA-512", "content": hashlib.sha512(path.read_bytes()).hexdigest()}],
        "properties": [
            {"name": "bsi:component:filename", "value": path.name},
            {"name": "bsi:component:executable", "value": "non-executable"},
            {"name": "bsi:component:archive", "value": "archive"},
            {"name": "bsi:component:structured", "value": "structured"},
        ],
    }


def main() -> None:
    out, files = Path(sys.argv[1]), sorted(map(Path, sys.argv[2:]))
    raw = ROOT / "python" / "bom-raw.json"
    command = ["cargo", "cyclonedx", "--manifest-path", str(ROOT / "python/Cargo.toml"), "--format", "json"]
    command += ["--spec-version", "1.6", "--target", "all", "--override-filename", raw.stem]
    try:
        subprocess.run(command, check=True)
        text = raw.read_text(encoding="utf-8")
    finally:
        raw.unlink(missing_ok=True)

    # The crate and the Python package are the only components with a local path.
    root = json.loads(text)["metadata"]["component"]
    version = root["version"]
    crate = f"pkg:cargo/stromkennzeichnung@{version}"
    package = f"pkg:pypi/stromkennzeichnung@{version}"
    local = next(c for c in json.loads(text)["components"] if c["name"] == "stromkennzeichnung")
    for component, purl in ((root, package), (local, crate)):
        text = text.replace(json.dumps(component["bom-ref"]), json.dumps(purl))
        text = text.replace(json.dumps(component["purl"]), json.dumps(purl))

    bom = json.loads(text)
    component = bom["metadata"]["component"]
    component["name"] = "stromkennzeichnung"
    component["components"] = [shipped(path) for path in files]
    bom["metadata"]["manufacturer"] = {"name": "stromkennzeichnung", "url": [REPOSITORY]}
    bom["metadata"].setdefault("properties", []).append(
        {"name": "stromkennzeichnung:sbom:scope", "value": SCOPE}
    )

    text = json.dumps(bom, indent=2, ensure_ascii=False)
    wrong = [path.name for path in files if version not in path.name]
    unhashed = [c["name"] for c in bom["components"] if not c.get("hashes") and c["purl"] != crate]
    refs = {c["bom-ref"] for c in bom["components"]} | {package}
    dangling = {ref for d in bom["dependencies"] for ref in [d["ref"], *d.get("dependsOn", [])]} - refs
    for problem, found in {
        "paths of the build machine": re.findall(r"file://[^\"]*", text),
        f"files not of {version}": wrong,
        "crates without a checksum": unhashed,
        "unknown references": sorted(dangling),
    }.items():
        if found:
            sys.exit(f"{problem}: {found}")
    if not files:
        sys.exit("no shipped files")
    out.write_text(text + "\n", encoding="utf-8")
    print(f"{out}: {len(files)} files, {len(bom['components'])} crates")


if __name__ == "__main__":
    main()

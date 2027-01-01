"""The command: the label of a case in a JSON file."""

from __future__ import annotations

import argparse
import sys
from importlib.resources import files

from . import LabelError, gas, load


def main() -> int:
    """Print the label of a file; 1 if it is refused, 2 for wrong usage."""
    parser = argparse.ArgumentParser(
        prog="stromkennzeichnung",
        description="The German label for electricity (§ 42 EnWG) or gas (§ 42d EnWG), from a file.",
        epilog="Start with: stromkennzeichnung --example case.json",
    )
    parser.add_argument("case", metavar="case.json", help="the file with reference figures and portfolio")
    parser.add_argument("--gas", action="store_true", help="the label for gas and hydrogen")
    parser.add_argument("--json", action="store_true", help="print the label as JSON instead of a table")
    parser.add_argument("--example", action="store_true", help="write a case to start from into the file")
    args = parser.parse_args()

    # Windows would otherwise write its own code page, which has no "₂".
    for stream in (sys.stdout, sys.stderr):
        if hasattr(stream, "reconfigure"):
            stream.reconfigure(encoding="utf-8")
    try:
        if args.example:
            # Written here and not by the shell: PowerShell would change the encoding. "x" never overwrites.
            with open(args.case, "xb") as file:
                file.write(
                    files(__package__).joinpath("gas.json" if args.gas else "example.json").read_bytes()
                )
            return 0
        label = gas.load(args.case) if args.gas else load(args.case)
    except (LabelError, OSError, UnicodeDecodeError) as error:
        print(f"stromkennzeichnung: {error}", file=sys.stderr)
        return 1
    print(label.to_json() if args.json else str(label).rstrip())
    return 0


if __name__ == "__main__":
    sys.exit(main())

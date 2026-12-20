"""Check closed Cargo admission fixtures with an independent expression grammar."""

import json
import re
from pathlib import Path


GRAMMAR = re.compile(
    r"test\x00--manifest-path\x00Cargo\.toml\x00--offline\x00--locked\x00"
    r"(?P<packages>(?:-p\x00[A-Za-z0-9_][A-Za-z0-9_-]*\x00){1,32})"
    r"(?:--lib|--test\x00[A-Za-z0-9_][A-Za-z0-9_-]*)\x00--no-fail-fast\x00--\x00"
    r"(?P<filters>(?:[A-Za-z_][A-Za-z0-9_]*(?:::[A-Za-z_][A-Za-z0-9_]*)*\x00){1,64})--exact"
)


def main():
    rows = json.loads(Path(__file__).with_suffix(".json").read_text(encoding="utf-8"))
    for row in rows:
        parsed = GRAMMAR.fullmatch("\x00".join(row["cargo"]))
        allowed = bool(parsed and row.get("store", "isolated") == "isolated"
                      and row.get("configuration", "prototype") == "prototype"
                      and row.get("offload", "never") == "never" and row.get("sourceRoot", True)
                      and not any(row.get(flag) for flag in ("capture", "hold", "releaseTransaction")))
        if allowed:
            packages = parsed["packages"].strip("\x00").split("\x00")[1::2]
            filters = parsed["filters"].strip("\x00").split("\x00")
            allowed = len(set(packages)) == len(packages) and len(set(filters)) == len(filters)
        assert allowed == row["allowed"], row
    print(f"{len(rows)} closed Cargo request cases passed")


if __name__ == "__main__":
    main()

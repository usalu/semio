#!/usr/bin/env python3
"""📅️ Monthly zone balance behind the scene diagrams, taken from the independent heat-flow account of the compliance oracle.

Usage: 🐍️.py <snapshot.json>; prints {"zones": [{"id", "qT", "qV", "qI", "qS", "eta", "qH", "qC"}]} with twelve kWh values per key.
"""
import importlib.util
import json
import sys
from pathlib import Path

sys.dont_write_bytecode = True
ACCOUNT = Path(__file__).resolve().parents[2] / "🔮️oracles/⚖️compliance/🐍️.py"


def account():
    spec = importlib.util.spec_from_file_location("din18599_account", ACCOUNT)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


if __name__ == "__main__":
    zones = account().building(json.loads(Path(sys.argv[1]).read_text(encoding="utf-8")))["zones"]
    print(json.dumps({"zones": [{"id": zone, **{key: [float(row[key]) for row in months] for key in months[0]}} for zone, months in zones]}))

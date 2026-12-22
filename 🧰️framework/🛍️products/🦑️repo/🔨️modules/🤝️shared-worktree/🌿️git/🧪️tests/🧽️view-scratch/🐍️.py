"""🧽️ Independent Python oracle (standard library only) of the ticket scratch the working-tree view leaves out: an untracked path below `<root>/<ticket path>/<scripts>/<lane>/<proofPrefix>*/<file>` is scratch, anything else (a modified or deleted entry, a path outside the tickets, a folder that does not start with the prefix, a file directly in the lane folder) stays in the view; the view digest is the sha-256 of the sorted kept lines. Reads the names from the schema. `python3 🐍️.py` rewrites the vectors, `--check` fails when they are stale."""
import hashlib
import json
import os
import re
import sys
import importlib.util
import pathlib

HELPER = "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py"
SPEC = importlib.util.spec_from_file_location("fixture_update", next(folder / HELPER for folder in pathlib.Path(__file__).resolve().parents if (folder / HELPER).is_file()))
fixtures = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(fixtures)

HERE = os.path.dirname(os.path.abspath(__file__))
SCHEMA = os.environ.get("GIT_SCHEMA") or os.path.join(HERE, "..", "..", "🧬️schema", "🔣️.json")
RULES = json.load(open(SCHEMA, encoding="utf-8"))["definitions"]["ViewScratch"]["const"]
TARGET = os.path.join(HERE, "🔣️.json")
PATTERN = re.compile("^" + re.escape(RULES["root"]) + "(?:[^/]+/)+" + re.escape(RULES["scripts"]) + "/[^/]+/" + re.escape(RULES["proofPrefix"]) + "[^/]*/.+$")
ROOT = RULES["root"]


def scratch(path):
    return PATTERN.match(path) is not None


def view(lines):
    kept = sorted((line for line in lines if not (line.startswith("?? ") and scratch(line[3:]))), key=lambda line: line.encode("utf-8"))
    return {"lines": kept, "digest": hashlib.sha256("\n".join(kept).encode("utf-8")).hexdigest()}


def build():
    ticket = ROOT + "🎆️26/🌙️11/☀️13/SOME-TICKET/"
    paths = [
        ticket + "🧰️scripts/H1/proof/m0.ts",
        ticket + "🧰️scripts/H1/proof-collect/deep/m1.ts",
        ticket + "🧰️scripts/H1/proofs/m2.json",
        ticket + "🧰️scripts/H1/make-proof.py",
        ticket + "🧰️scripts/H1/probe/m3.ts",
        ticket + "🧰️scripts/proof/m4.ts",
        ticket + "📝️notes/proof/m5.ts",
        ticket + "🧰️scripts/H1/proof",
        ROOT + "🧰️scripts/H1/proof/m6.ts",
        ROOT.replace("tickets/", "other/") + "x/🧰️scripts/H1/proof/m7.ts",
        "src/🧰️scripts/H1/proof/m8.ts",
        ticket + "result.md",
    ]
    cases = [{"path": path, "scratch": scratch(path)} for path in paths]
    lines = ["?? " + path for path in paths] + ["?? a/new.ts", " M " + paths[0], "AD " + paths[1], " M a/old.ts"]
    return {"cases": cases, "lines": lines, "view": view(lines), "without": view([line for line in lines if not (line.startswith("?? ") and scratch(line[3:]))])}


if __name__ == "__main__":
    text = json.dumps(build(), ensure_ascii=False, indent=1) + "\n"
    try:
        fixtures.expect_fixture(TARGET, text)
    except fixtures.FixtureMismatch as mismatch:
        sys.exit(str(mismatch))

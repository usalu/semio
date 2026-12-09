"""🔬️ Independent oracle for the canonical TurnResult wire: python3 🐍️turn-result-oracle.py [fixture]

Re-emits every fixture row's `input` (the serde shape of one TurnResult) with Python's own JSON writer and compares the bytes with the row's `expected` wire: `{"Ok":<turn>}`, compact separators, UTF-8 text, lowercase `\\u00xx` control escapes. The one shape difference from serde is the borrowed wire's decimal-string lifecycle `requestSequence`, which the oracle applies itself. Shares no code with the Rust inline encoder, the generic encoder or serde_json.
"""
import json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, *[".."] * 7))
FIXTURE = sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, "🧰️framework", "🛍️products", "💻️os", "🔨️modules", "🔌️plugin", "⚛️reactor", "🎟️context", "🌉️call", "📤️turn-output", "🧪️tests", "🧫️turn-result.json")


def wire(turn):
    turn = json.loads(json.dumps(turn))
    receipt = turn.get("lifecycleReceipt")
    if receipt is not None:
        receipt["requestSequence"] = str(receipt["requestSequence"])
    return json.dumps({"Ok": turn}, separators=(",", ":"), ensure_ascii=False)


def main():
    cases = json.load(open(FIXTURE, encoding="utf-8"))["cases"]
    failed = 0
    for row in cases:
        got = wire(row["input"])
        same = got == row["expected"] and json.loads(row["expected"])["Ok"].keys() >= {"retainedReceipt", "uiPatches", "effects", "status"}
        failed += not same
        print(("ok   " if same else "FAIL ") + row["name"] + f" ({len(got.encode('utf-8'))} bytes, inline={row['inline']}, serde={row['serde']})")
        if not same:
            print("  oracle  :", got[:200])
            print("  fixture :", row["expected"][:200])
    names = [row["name"] for row in cases]
    assert len(names) == len(set(names)), "row names are unique"
    assert any(row["inline"] for row in cases) and any(not row["inline"] for row in cases), "the fixture covers inline and generic-only shapes"
    print(f"{len(cases) - failed}/{len(cases)} rows agree")
    sys.exit(1 if failed else 0)


main()

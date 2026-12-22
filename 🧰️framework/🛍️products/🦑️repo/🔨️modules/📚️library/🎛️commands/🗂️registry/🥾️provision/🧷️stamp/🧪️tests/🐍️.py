"""🐍️ Recomputes every key of the language-agnostic fixture with Python's hashlib, independent of the TypeScript implementation.

Usage: python3 🐍️.py (`SEMIO_FIXTURES_UPDATE=1` rewrites the keys)
"""
import hashlib, json, os, sys
import importlib.util, pathlib

HELPER = "🧰️framework/🔨️modules/🧪️test/🧫️fixture-update/🐍️.py"
SPEC = importlib.util.spec_from_file_location("fixture_update", next(folder / HELPER for folder in pathlib.Path(__file__).resolve().parents if (folder / HELPER).is_file()))
fixtures = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(fixtures)

HERE = os.path.dirname(os.path.abspath(__file__))
FIXTURE = os.path.join(HERE, "🔣️.json")


def keys(parts):
    head = ["protocol\tdependency-stamp/v1", "lock\t" + parts["lock"]]
    head += ["input\t%s\t%s" % (r["path"], r["sha256"]) for r in sorted(parts["inputs"], key=lambda r: r["path"].encode())]
    head += ["manifest\t%s\t%s" % (r["path"], r["sha256"]) for r in sorted(parts["manifests"], key=lambda r: r["path"].encode())]
    head += ["store\t%s\t%s" % (parts["store"]["path"], parts["store"]["identity"])]
    tail = ["generation\t" + parts["generation"]] + ["receipt\t" + n for n in sorted(parts["receipts"], key=lambda n: n.encode())]
    digest = lambda lines: hashlib.sha256(("\n".join(lines) + "\n").encode()).hexdigest()
    return digest(head + tail), digest(head)


def main():
    data = json.load(open(FIXTURE, encoding="utf-8"))
    for case in data["cases"]:
        case["key"], case["source"] = keys(case["parts"])
    try:
        fixtures.expect_fixture(FIXTURE, json.dumps(data, ensure_ascii=False, indent=2) + "\n")
    except fixtures.FixtureMismatch as mismatch:
        sys.exit(str(mismatch))


if __name__ == "__main__":
    main()

"""🥒️ Runs the oracle side of the EN 1996 features round-trip, oracle-comparison and catalogue over every row of their tables and counts rows against rows run. It covers no Rust side: that needs `repo test-file` on the feature. Exit 1 on a red row or on zero rows."""
import collections, hashlib, importlib.util, math, pathlib, sys, types

ROOT = next(p for p in pathlib.Path(__file__).resolve().parents if (p / "CLAUDE.md").is_file())
TESTS = ROOT / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪨️en1996/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests"
captured = {}


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def binding(case):
    module = load(case, next(TESTS.glob(f"*{case}")) / "🐍️.py")
    steps = module._layer()
    module._layer = lambda: steps
    steps.norm_adapter = lambda bound: bound
    return module.adapter()


def table(case):
    lines = (next(TESTS.glob(f"*{case}")) / "🥒️.feature").read_text(encoding="utf8").split("\n")
    rows = [[c.strip() for c in line.strip().split("|")[1:-1]] for line in lines if line.strip().startswith("|")]
    return [dict(zip(rows[0], row)) for row in rows[1:]]


def catalogue(row, evaluate):
    numbers, texts = {}, {}
    for part in filter(None, (p.strip() for p in row["inputs"].split(";"))):
        if "=" in part:
            key, value = part.split("=", 1)
            numbers[key] = float(value)
        else:
            key, value = part.split(":", 1)
            texts[key] = value
    result = evaluate(row["entry"], row["annex"], numbers, texts)
    got = result.get("outputs", result)[row["key"]]
    got = got["value"] if isinstance(got, dict) else got
    if not math.isclose(got, float(row["expected"]), rel_tol=float(row["tolerance"]), abs_tol=1e-15):
        raise AssertionError(f"{got} against {row['expected']}")


def comparison(row, blessed):
    quantities = blessed(str(TESTS / "🧫️fixtures/🔮️oracle-cases" / row["fixture"]))
    if not quantities or not all(math.isfinite(v) for v in quantities.values()):
        raise AssertionError("no finite quantity")
    print(" ", row["id"], len(quantities), "quantities")


def round_trip(row, restores):
    folder = TESTS / "🧫️fixtures/🧬️mutations" / row["dir"] / row["fixture"]
    if restores(str(folder / "🔣️.before.json"), str(folder / "🔣️.mutation.json")) is not True:
        raise AssertionError("the inverse does not restore the before-snapshot")


def run(case, check):
    rows, red = table(case), []
    for row in rows:
        try:
            check(row)
        except Exception as reason:
            red.append(f"  {row['id']}: {type(reason).__name__}: {str(reason)[:300]}")
    print(case, "rows", len(rows), "red", len(red), *red, sep="\n" if red else " ")
    return bool(red) or not rows


oracle = binding("en1996-catalogue").oracle_example
blessed = binding("oracle-comparison-en1996-1").oracle_comparison
sys.modules["semio_repo_test"] = types.SimpleNamespace(Adapter=object, Outcome=collections.namedtuple("Outcome", "projection raw", defaults=(b"",)), digest=lambda data: hashlib.sha256(data).hexdigest())
load("🐍️", ROOT / "✏️s/🔌️plugins/📕️norm/🔮️oracles/🏃️execution/🐍️.py")
restores = binding("round-trip-en1996-1").oracle_round_trip
sys.exit(1 if run("round-trip-en1996-1", lambda r: round_trip(r, restores)) | run("en1996-catalogue", lambda r: catalogue(r, oracle)) | run("oracle-comparison-en1996-1", lambda r: comparison(r, blessed)) else 0)

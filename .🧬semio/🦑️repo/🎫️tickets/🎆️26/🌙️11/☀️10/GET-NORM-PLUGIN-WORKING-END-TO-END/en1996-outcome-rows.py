"""🚦️ Evaluates every check-outcome row of EN 1996 through the feature's own oracle adapter and prints the counts per expected status, the red rows and the rows whose verdict the oracle takes from an unverified registry row. `--write` sets the status of a row to the oracle's verdict, the utilisation stays. Exit 1 on a red row or on zero rows."""
import collections, importlib.util, pathlib, re, sys

ROOT = next(p for p in pathlib.Path(__file__).resolve().parents if (p / "CLAUDE.md").is_file())
TESTS = ROOT / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪨️en1996/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests"
CASE = TESTS / "🚦️check-outcome-en1996-1"
spec = importlib.util.spec_from_file_location("en1996_outcome", CASE / "🐍️.py")
adapter = importlib.util.module_from_spec(spec)
spec.loader.exec_module(adapter)
steps = adapter._layer()
feature = CASE / "🥒️.feature"
rows, red, cache, out = collections.Counter(), [], {}, []
changes = collections.Counter()
for line in feature.read_text(encoding="utf8").split("\n"):
    cells = [c.strip() for c in line.split("|")[1:-1]]
    if len(cells) == 6 and cells[1].startswith("shared://"):
        ident, fixture, check, status, utilisation, tolerance = cells
        path = str(TESTS / "🧫️fixtures" / fixture.removeprefix("shared://"))
        if path not in cache:
            cache[path] = adapter.outcomes(steps, path)
        got = steps.check_outcome(cache[path], check)
        rows[status] += 1
        near = abs(got["utilisation"] - float(utilisation)) <= float(tolerance) * max(abs(float(utilisation)), 1e-12)
        if got["status"] != status or not near:
            red.append((ident, check, status, got["status"], utilisation, got["utilisation"]))
            changes[(status, got["status"])] += 1
            if "--write" in sys.argv and near:
                line = re.sub(rf"\| {status} \| {re.escape(utilisation)} \|", f"| {got['status']} | {utilisation} |", line, count=1)
    out.append(line)
if "--write" in sys.argv:
    feature.write_text("\n".join(out), encoding="utf8")
print("rows", sum(rows.values()), dict(rows), "documents", len(cache), "red", len(red), {f"{a}->{b}": n for (a, b), n in changes.items()})
for item in red if "--list" in sys.argv else []:
    print(*item)
sys.exit(1 if red or not rows else 0)

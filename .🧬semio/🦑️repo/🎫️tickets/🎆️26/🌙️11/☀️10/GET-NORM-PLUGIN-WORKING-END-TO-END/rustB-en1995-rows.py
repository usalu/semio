"""🚦️ Runs the Python oracle side of the EN 1995 check-outcome table against its committed rows, without cargo."""
import glob, importlib.util, math, sys

A = glob.glob("✏️s/🔌️plugins/📕️norm/🗿️artifacts/*en1995/*/*/*/*/")[0]
CASE = A + "🧪️tests/🚦️check-outcome-en1995-1/"


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


case = load("case", CASE + "🐍️.py")
steps = case._layer()
cache, failed, rows = {}, [], 0
for line in open(CASE + "🥒️.feature", encoding="utf-8"):
    cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
    if len(cells) != 6 or cells[0] == "id" or not cells[1].startswith("shared://"):
        continue
    rows += 1
    ident, fixture, check, status, utilisation, tolerance = cells
    try:
        if fixture not in cache:
            cache[fixture] = case.outcomes(steps, A + "🧪️tests/🧫️fixtures/" + fixture.removeprefix("shared://"))
        got = steps.check_outcome(cache[fixture], check)
        if got["status"] != status or not math.isclose(got["utilisation"], float(utilisation), rel_tol=float(tolerance), abs_tol=1e-12):
            failed.append(f"{ident} {check} {fixture[9:]}: expected {status} {utilisation}, got {got['status']} {got['utilisation']}")
    except Exception as error:
        failed.append(f"{ident} {check} {fixture[9:]}: {type(error).__name__} {str(error)[:200]}")
print("rows", rows, "fixtures", len(cache), "failed", len(failed))
print("\n".join(failed[:40]))

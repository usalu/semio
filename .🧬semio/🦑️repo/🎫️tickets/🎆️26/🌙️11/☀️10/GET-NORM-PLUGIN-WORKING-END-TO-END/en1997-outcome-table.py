"""🚦️ Compares every row of the EN 1997 check-outcome table with the Python oracle through the committed adapter: `python3 -I en1997-outcome-table.py <subset any folder>` prints one line per differing row and the counts."""

import collections
import functools
import importlib.util
import pathlib
import sys

SUBSET = pathlib.Path(sys.argv[1])
CASE = SUBSET / "🧪️tests" / "🚦️check-outcome-en1997-1"


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def rows():
    for line in (CASE / "🥒️.feature").read_text(encoding="utf-8").splitlines():
        cells = [cell.strip() for cell in line.split("|")[1:-1]]
        if len(cells) == 6 and cells[0] != "id":
            yield cells


adapter = load("en1997_outcome_adapter", CASE / "🐍️.py")
steps = adapter._layer()
answers = functools.lru_cache(maxsize=None)(lambda fixture: adapter.outcomes(steps, SUBSET / "🧪️tests" / "🧫️fixtures" / fixture.removeprefix("shared://")))
counts = collections.Counter()
for row_id, fixture, check, status, utilisation, tolerance in rows():
    got = steps.check_outcome(answers(fixture), check)
    expected = float(utilisation)
    near = abs(got["utilisation"] - expected) <= float(tolerance) * max(abs(expected), 1e-12)
    counts["rows"] += 1
    counts["expects " + status] += 1
    if got["status"] != status or not near:
        counts["differs"] += 1
        print(row_id, check, "table", status, utilisation, "oracle", got["status"], repr(got["utilisation"]))
print(dict(counts))

"""📊️ Prints per lane how many tool runs ended in the last minutes, with median run and waiting time: `python3 slots.py [minutes]`."""
import pathlib, statistics, sys, time
since = time.time() - 60 * float((sys.argv + ["5"])[1])
for lane in ("proof", "render", "quick"):
    file = pathlib.Path(__file__).parent / "🗑️generated" / "slots" / lane / "ledger"
    rows = [list(map(float, line.split())) for line in file.read_text().splitlines()] if file.exists() else []
    rows = [row for row in rows if row[0] + row[1] > since]
    print(lane, len(rows), *(f"{name} {statistics.median(row[index] for row in rows):.0f}s" for name, index in (("run", 1), ("wait", 2)) if rows))

# 🔁️ norm-queue-again.py <queue file> "<norm> test-small…": lets a finished small run run once more, after the other small runs.
import os, sys
queue, line = sys.argv[1:3]
lines = [entry.rstrip("\n") for entry in open(queue)]
if line in lines: lines.remove(line)
lines.insert(lines.index("shared shared-tests"), line)
started = [entry.rstrip("\n") for entry in open(queue + ".started")]
for path, rows in ((queue, lines), (queue + ".started", [entry for entry in started if entry != line] or ["# started runs"])):
    open(path + ".new", "w").write("\n".join(rows) + "\n"); os.replace(path + ".new", path)
print([entry for entry in lines if entry not in started or entry == line])

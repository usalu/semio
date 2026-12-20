"""🪩️ Independent model of a wait for a task under a budget: the answer is true when the task settles strictly before the budget ends, else false. Reads {"cases":[{"settleAt":ms|null,"budgetAt":ms}]} and writes {"answers":[bool]}.
Der unabhängige Rechner des Wartens auf eine Aufgabe unter einem Zeitbudget."""
import json
import sys

cases = json.load(sys.stdin)["cases"]
json.dump({"answers": [row["settleAt"] is not None and row["settleAt"] < row["budgetAt"] for row in cases]}, sys.stdout)

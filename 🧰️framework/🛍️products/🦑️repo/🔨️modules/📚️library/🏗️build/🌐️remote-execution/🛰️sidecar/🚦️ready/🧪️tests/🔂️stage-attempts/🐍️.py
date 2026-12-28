"""🔮️ Independent oracle of the failed runs a stage already has: reads the vectors named in the argument and prints the count per row."""
import json,sys

rows=json.load(open(sys.argv[1],encoding="utf-8"))
owned=[{row["failure"]["stage"]:row["attempts"]} if row["failure"] else {} for row in rows]
print(json.dumps([row["attempts"] if row["stage"] is None else counts.get(row["stage"],0) for row,counts in zip(rows,owned)]))

import json,sys
"""🐍️ Independent oracle of the relayout leftovers plan: reads `{staleMilliseconds,nowMs,leftovers}` rows from stdin and prints the paths that go."""
rows=json.load(sys.stdin)
print(json.dumps([[row["path"] for row in sorted((r for r in c["leftovers"] if not r["held"] and c["nowMs"]-r["touchedMs"]>=c["staleMilliseconds"]),key=lambda r:(r["touchedMs"],r["path"]))] for c in rows]))

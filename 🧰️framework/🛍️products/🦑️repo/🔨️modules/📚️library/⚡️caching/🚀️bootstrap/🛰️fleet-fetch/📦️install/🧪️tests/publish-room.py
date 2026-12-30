"""🔮️ Independent model of whether a publication finds room on the store, over `publish-room-vectors.json`: prints the decision of every case."""
import json,sys
vectors=json.load(open(sys.argv[1]))
print(json.dumps({row["id"]:row["freeBytes"] is not None and row["freeBytes"]>=44*1024**3 for row in vectors["cases"]}))

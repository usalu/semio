"""🎻 Independent model of the orchestrator memory: reads the fixture and the authored table (standard library only). usage: python -I this.py fixture.json table.json"""
import json, math, sys

fixture, table = (json.load(open(path, encoding="utf8")) for path in sys.argv[1:3])


def model(row):
    head = row["args"][: row["args"].index("--")] if "--" in row["args"] else row["args"]
    for entry in table["orchestrators"]:
        if head[: len(entry["segments"])] == entry["segments"]:
            return max(entry["megabytes"], math.ceil(row["residentMegabytes"]))
    return None


print(json.dumps([model(row) for row in fixture["commands"]]))

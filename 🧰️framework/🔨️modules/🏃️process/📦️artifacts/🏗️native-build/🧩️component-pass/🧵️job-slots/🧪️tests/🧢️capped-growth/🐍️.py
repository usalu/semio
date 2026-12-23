"""🧢 Independent model of the forecast a machine can hold: reads the fixture path, prints one result per case (standard library only). usage: python -I this.py fixture.json"""
import json, sys

data = json.load(open(sys.argv[1], encoding="utf8"))


def model(row):
    largest = sorted(row["finals"], reverse=True)
    fitted = next((units for units in range(row["units"], 0, -1) if sum(largest[:units]) <= row["room"]), 1)
    megabytes = sum(largest[:fitted])
    if row["baseline"] + megabytes > row["ceiling"]:
        return {"units": fitted, "megabytes": megabytes, "outcome": "refused", "asks": []}
    short = row["baseline"] + megabytes - row["grant"]
    return {"units": fitted, "megabytes": megabytes, "outcome": "completed", "asks": [short] if short > 0 else []}


print(json.dumps([model(row) for row in data["cases"]]))

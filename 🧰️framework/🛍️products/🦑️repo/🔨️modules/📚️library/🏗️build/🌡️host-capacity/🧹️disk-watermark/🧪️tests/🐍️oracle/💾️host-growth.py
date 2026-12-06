"""Independent Python implementation of the host growth of a heavy command: reads a list of cases from stdin and prints the host growth and the host free bytes the command waits for."""
import json
import sys


def reclaimable(image):
    if "allocatedBytes" not in image:
        return 0
    return max(0, image["allocatedBytes"] - (image["capacityBytes"] - image["freeBytes"]))


def case(row):
    image = row.get("image")
    growth = row["needBytes"] if image is None else max(0, row["needBytes"] - reclaimable(image))
    required = row["hardBytes"] + growth if growth > 0 or image is None else min(row["hardBytes"], row["emergencyBytes"])
    return {"growth": growth, "required": required}


print(json.dumps([case(row["input"]) for row in json.load(sys.stdin)]))

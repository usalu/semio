"""🧺️ The limit of a store by the rules of its schema, written a second time: argument 1 is the schema of the store, argument 2 the policy of the machine budget, argument 3 the vectors; prints the limit and the bytes that only held entries can give for every vector."""
import json, math, sys

store = json.load(open(sys.argv[1]))["definitions"]
policy, machine = store["Policy"]["const"], json.load(open(sys.argv[2]))
STEP, SIZING = machine["alignBytes"], policy["sizing"]
down = lambda value: math.floor(value / STEP) * STEP

def rows(vectors):
    for row in vectors:
        total, free, held = row["totalBytes"], row["freeBytes"], row["storeBytes"]
        role = next(entry for entry in SIZING["roles"] if entry["id"] == row["role"])
        floor = min(machine["hostFreeFloorBytes"], max(STEP, down(total * machine["hostFreeFloorPercent"] / 100)))
        reserve = min(total // 2, max(total * role["reservePercent"] // 100, min(role["reserveFloorBytes"], total * SIZING["reserveFloorMaxPercent"] // 100), floor))
        hard = max(policy["minimumCapBytes"], down(held + free - reserve))
        yield reserve, hard

print(json.dumps([{"reserveBytes": reserve, "hardBytes": hard} for reserve, hard in rows(json.load(open(sys.argv[3])))]))

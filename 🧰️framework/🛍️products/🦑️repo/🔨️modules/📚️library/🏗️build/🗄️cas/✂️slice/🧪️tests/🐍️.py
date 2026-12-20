"""✂️ Independent model of the slices of the host store: the bytes a pass has to free, the share of each shard, and which objects a pass of batches of shards leaves, oldest first up to the step of each batch. Reads {"policy","usedBytes","partitionNeed","batch","objects"} from stdin and writes {"need","step","survivors"}.
Der unabhängige Rechner der Scheiben des Host-Speichers."""
import json
import math
import sys

request = json.load(sys.stdin)
policy = request["policy"]
used = request["usedBytes"]
cap = policy["capBytes"]
threshold = policy["lowWatermark"] if request.get("running") else policy["highWatermark"]
need = max(0, math.ceil(used - cap * policy["lowWatermark"]) if used > cap * threshold else 0, request["partitionNeed"])
objects = request["objects"]
shards = sorted({row["shard"] for row in objects})
step = math.ceil(need / len(shards)) if need > 0 and shards else 0
survivors = []
for at in range(0, len(shards), request["batch"]):
    group = shards[at:at + request["batch"]]
    rows = sorted((row for row in objects if row["shard"] in group), key=lambda row: (row["access"], row["name"]))
    target = step * len(group)
    freed = 0
    gone = set()
    if target > 0:
        for row in rows:
            gone.add(row["name"])
            freed += row["size"]
            if freed >= target:
                break
    survivors += [row["name"] for row in rows if row["name"] not in gone]
json.dump({"need": need, "step": step, "survivors": sorted(survivors)}, sys.stdout)

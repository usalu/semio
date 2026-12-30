import json,sys

def collects(model,case):
    store=case["heldBytes"]+case["incomingBytes"]>model["highWatermark"]*case["capBytes"]
    used=case["totalBytes"]-case["freeBytes"]+case["incomingBytes"]+case["besideBytes"]
    return store or used>=case["highUsedFraction"]*case["totalBytes"]

model=json.load(sys.stdin)
json.dump([collects(model,case) for case in model["cases"]],sys.stdout)

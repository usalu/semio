import json
import sys


def decide(config, case):
    need = config["peakMegabytes"] + config["footprintMegabytes"]
    grant = case["grantMegabytes"]
    alone = need > grant
    held = grant if alone else need
    free = grant - held
    if case["slots"] <= 0:
        return {"during": "wait"}
    if alone or config["footprintMegabytes"] <= free:
        return {"during": "fleet"}
    return {"during": "wait", "reason": "fleet-grant", "free": free}


config = json.load(sys.stdin)
json.dump([decide(config, case) for case in config["cases"]], sys.stdout)

"""🐍️ Independent oracle of the service log rotation: the content of each log and of its kept tail afterwards."""
import json, sys

ROTATED = ("semio-fleet-relay.log", "semio-fleet-compact.log", "semio-fleet-cache.log")

def rotate(case):
    result = {}
    for name, text in case["logs"].items():
        over = case["platform"] == "darwin" and name in ROTATED and len(text) > case["maxBytes"]
        result[name] = ["", text[-case["keepBytes"]:]] if over else [text, None]
    return result

with open(sys.argv[1], encoding="utf-8") as source:
    print(json.dumps([rotate(case) for case in json.load(source)]))

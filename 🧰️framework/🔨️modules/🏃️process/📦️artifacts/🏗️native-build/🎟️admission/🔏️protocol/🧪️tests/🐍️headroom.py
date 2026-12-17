import copy
import hashlib
import json
import sys

request = json.load(sys.stdin)
def clean(value):
    if isinstance(value, dict):
        return {key: clean(item) for key, item in value.items() if not (key in ("description", "title", "$comment") and isinstance(item, str))}
    if isinstance(value, list):
        return [clean(item) for item in value]
    return value

def digest(definitions):
    wire = {name: definitions[name] for name in definitions["WireProtocolV1"]["const"]}
    return hashlib.sha256(json.dumps(clean(wire), ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode()).hexdigest()

definitions = request["definitions"]
def without_heartbeat(source):
    value = copy.deepcopy(source)
    del value["HeartbeatV1"]
    value["WireProtocolV1"]["const"].remove("HeartbeatV1")
    return value

def without_growth(source):
    value = copy.deepcopy(source)
    del value["HeadroomV1"]["properties"]["growthRequired"]
    del value["HeadroomV1"]["allOf"]
    return value

print(json.dumps([digest(without_growth(without_heartbeat(definitions))), digest(without_growth(definitions)), digest(without_heartbeat(definitions)), digest(definitions)]))

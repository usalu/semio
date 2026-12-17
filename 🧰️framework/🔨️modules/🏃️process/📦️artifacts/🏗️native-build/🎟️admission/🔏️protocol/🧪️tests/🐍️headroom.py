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
prior = copy.deepcopy(definitions)
headroom = prior[request["fixture"]["definition"]]
del headroom["properties"][request["fixture"]["addedProperty"]]
del headroom[request["fixture"]["addedConstraint"]]
print(json.dumps([digest(definitions), digest(prior)]))

"""🔏️ Independently checks the selected graph's authored semantics revision."""
from hashlib import sha256
import json
from pathlib import Path
import sys


def canonical(value):
    if isinstance(value, dict):
        keys = sorted(value, key=lambda key: key.encode("utf-16-be"))
        return {key: canonical(value[key]) for key in keys}
    if isinstance(value, list):
        return [canonical(item) for item in value]
    return value


def digest(value):
    body = json.dumps(canonical(value), ensure_ascii=False, separators=(",", ":"))
    return sha256(body.encode()).hexdigest()


root = Path(sys.argv[1])


def load(relative):
    return json.loads((root / relative).read_bytes())


protocol = load("📥️inference/🔖️stamps/🧬️schema/🔣️.json")["definitions"]["Protocol"]["const"]
corpus = digest(load("📥️inference/🔖️stamps/🧮️conformance/🔣️.json"))
schema = digest(load("🧬️schema/🔣️.json"))
semantics = digest({
    "stamps": {name: row["stamp"] for name, row in protocol["inferrers"].items()},
    "derived": sorted(protocol["derived"]),
    "corpus": corpus,
    "graphSchema": schema,
})
exchange = "📥️load/🤝️selected-exchange/🧬️schema"
history = load(f"{exchange}/📏️revision.json")["history"]
policy = load(f"{exchange}/🔣️.json")["definitions"]["Policy"]["const"]
assert history[-1] == {"revision": policy["revision"], "digest": semantics}
assert semantics not in {row["digest"] for row in history[:-1]}
print(json.dumps({"revision": policy["revision"], "semantics": semantics, "schema": schema, "corpus": corpus}))

#!/usr/bin/env python3
"""🐍️ Independent oracle of the contract compatibility classes: it reads `../../🧬️schema/🤝️compatibility.json` and the vectors next to it, builds the facts of the base and of the edited contract with its own walker, and prints `ok` when every case is classified as the vector says. It shares no code with `../../🤝️compatibility/🦀️.rs`.
usage: 🐍️.py   check every vector (contracts, and the pinned declarations of the launcher namespace, which keep only the subtrees at `paths`)
as a module (loaded by path): compatible(policy, embedded, live) -> bool
Python 3.9 compatible."""
import copy, json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
ADMISSION = os.path.join(HERE, "..", "..")
CARGO = os.path.join(ADMISSION, "..", "🦀️cargo", "📥️request", "🧬️schema", "🔣️.json")
POLICY = os.path.join(ADMISSION, "🧬️schema", "🤝️compatibility.json")

def esc(key): return key.replace("~", "~0").replace("/", "~1")
def delimited(text, root): return text.startswith(root) and text[len(root):len(root) + 1] in ("/", "=", "[", "#")

def flatten(policy, document):
    facts, optional = set(), set()
    ignored, hidden, opaque_keys = set(policy["ignoredKeywords"]), set(policy["ignoredDefinitions"]), set(policy["opaqueKeywords"])
    def walk(value, path, opaque, names):
        if isinstance(value, dict):
            facts.add(path + "#object")
            if not opaque and not names and isinstance(value.get("properties"), dict):
                required = set(value.get("required", []))
                optional.update(path + "/properties/" + esc(name) for name in value["properties"] if name not in required)
            for key, child in value.items():
                if not opaque and not names and key in ignored: continue
                if names and path.endswith("/definitions") and key in hidden: continue
                walk(child, path + "/" + esc(key), opaque or (not names and key in opaque_keys), (not opaque and not names and key in ("properties", "definitions")))
        elif isinstance(value, list):
            facts.add(path + "#array")
            for index, row in enumerate(value):
                if isinstance(row, (dict, list)): walk(row, "%s/%d" % (path, index), opaque, False)
                else: facts.add("%s[%s]" % (path, json.dumps(row)))
        else:
            facts.add("%s=%s" % (path, json.dumps(value)))
    walk(document, "", False, False)
    return facts, optional

def compatible(policy, embedded, live):
    known, _ = flatten(policy, embedded)
    now, optional = flatten(policy, live)
    if not known <= now: return False
    added = now - known
    for fact in added:
        if not (policy["additiveOptionalProperties"] and any(delimited(fact, root) and not any(delimited(old, root) for old in known) for root in optional)): return False
    return True

def at(document, pointer):
    for part in [p for p in pointer.split("/") if p]: document = document[int(part)] if isinstance(document, list) else document[part]
    return document

def edit(document, step):
    if step["op"] == "push": return at(document, step["at"]).append(step["value"])
    parent, key = step["at"].rsplit("/", 1)
    target = at(document, parent)
    if step["op"] == "remove": target.pop(int(key) if isinstance(target, list) else key)
    elif isinstance(target, list): target[int(key)] = step["value"]
    else: target[key] = step["value"]

def project(document, paths):
    out = {}
    for path in paths:
        source, target = document, out
        for depth, key in enumerate(path):
            if not isinstance(source, dict) or key not in source: return None
            source = source[key]
            target = target.setdefault(key, copy.deepcopy(source) if depth + 1 == len(path) else {})
    return out

def main():
    policy = json.load(open(POLICY, encoding="utf8"))
    vector = json.load(open(os.path.join(HERE, "🔣️.json"), encoding="utf8"))
    for case in vector["cases"]:
        base = json.load(open(CARGO, encoding="utf8")) if case["base"] == "cargo" else vector["bases"][case["base"]]
        live = copy.deepcopy(base)
        for step in case["edits"]: edit(live, step)
        if compatible(policy, base, live) != case["compatible"]: sys.exit("oracle disagrees: " + case["name"])
    for case in vector["declarations"]:
        base = vector["bases"][case["base"]]
        live = copy.deepcopy(base)
        for step in case["edits"]: edit(live, step)
        known, now = project(base, case["paths"]), project(live, case["paths"])
        verdict = known is not None and now is not None and compatible(policy, known, now)
        if verdict != case["compatible"]: sys.exit("oracle disagrees: " + case["name"])
    print("ok")

if __name__ == "__main__": main()

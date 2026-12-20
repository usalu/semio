#!/usr/bin/env python3
"""🐍️ Independent oracle of `../🟦️.ts` for the kinds `ledger` and `capacity-policy`: it shares no code with it and takes the facts rule of the admission oracle (`⌨️command/🛂️admission/🧪️tests/🤝️compatibility/🐍️.py`, loaded by path) for the contract part. Reads the cases of `🔣️.json` and prints one JSON line `{name, compatible}` per case.
usage: 🐍️.py
Python 3.9 compatible."""
import importlib.util, json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
ADMISSION = os.path.join(HERE, "..", "..", "..", "..", "..", "..", "..", "🏗️build", "⌨️command", "🛂️admission")
spec = importlib.util.spec_from_file_location("admission_oracle", os.path.join(ADMISSION, "🧪️tests", "🤝️compatibility", "🐍️.py"))
oracle = importlib.util.module_from_spec(spec); spec.loader.exec_module(oracle)
POLICY = json.load(open(os.path.join(ADMISSION, "🧬️schema", "🤝️compatibility.json"), encoding="utf8"))
NOTES = ("description", "title", "$comment")
NAMED = ("properties", "patternProperties", "definitions", "$defs", "dependencies")
DATA = ("const", "enum", "default", "examples")

def strip(value, named=False):
    if isinstance(value, list): return [strip(item) for item in value]
    if not isinstance(value, dict): return value
    return {k: (v if (not named and k in DATA) else strip(v, (not named) and k in NAMED)) for k, v in value.items() if named or k not in NOTES}

def ledger(document):
    declared = document.get("x-contract") if isinstance(document, dict) else None
    if not isinstance(declared, list): return None
    parts = {}
    for pointer in declared:
        node = document
        for part in pointer.split("/")[1:]:
            key = part.replace("~1", "/").replace("~0", "~")
            if isinstance(node, list): node = node[int(key)] if key.isdigit() and int(key) < len(node) else None
            elif isinstance(node, dict): node = node.get(key)
            else: node = None
            if node is None: return None
        parts[pointer] = strip(node)
    return {"x-contract": declared, "parts": parts}

def kind(value):
    if value is None: return 0
    if isinstance(value, bool): return 1
    if isinstance(value, (int, float)): return 2
    if isinstance(value, str): return 3
    if isinstance(value, list): return 4
    return 5

def conforms(compiled, checkout):
    if kind(compiled) != kind(checkout): return False
    return not isinstance(compiled, dict) or all(name in checkout and conforms(value, checkout[name]) for name, value in compiled.items())

def required_roots(document):
    out = set()
    hidden, opaque_keys, ignored = set(POLICY["ignoredDefinitions"]), set(POLICY["opaqueKeywords"]), set(POLICY["ignoredKeywords"])
    def esc(key): return key.replace("~", "~0").replace("/", "~1")
    def walk(value, path, opaque, names):
        if isinstance(value, dict):
            if not opaque and not names and isinstance(value.get("properties"), dict):
                needed = value.get("required", [])
                out.update(path + "/properties/" + esc(n) for n in value["properties"] if n in needed)
            for key, child in value.items():
                if not opaque and not names and key in ignored: continue
                if names and path.endswith("/definitions") and key in hidden: continue
                walk(child, path + "/" + esc(key), opaque or (not names and key in opaque_keys), (not opaque and not names and key in ("properties", "definitions")))
        elif isinstance(value, list):
            for index, row in enumerate(value):
                if isinstance(row, (dict, list)): walk(row, "%s/%d" % (path, index), opaque, False)
    walk(document, "", False, False)
    return out

def compatible_reading(embedded, live):
    known, _ = oracle.flatten(POLICY, embedded)
    now, optional = oracle.flatten(POLICY, live)
    if not known <= now: return False
    required = required_roots(live)
    for fact in now - known:
        free = any(oracle.delimited(fact, root) and not any(oracle.delimited(old, root) for old in known) for root in optional)
        under = any(oracle.delimited(fact, root) and (root + "#object") not in known and any(oracle.delimited(fact, top) for top in POLICY["additiveRequiredUnder"]) for root in required)
        listed = False
        if "/required[" in fact and fact.endswith("]"):
            head, _, rest = fact.rpartition("/required[")
            name = json.loads(rest[:-1])
            root = head + "/properties/" + name.replace("~", "~0").replace("/", "~1")
            listed = root in required and (root + "#object") not in known and any(oracle.delimited(fact, top) for top in POLICY["additiveRequiredUnder"])
        if not (free or under or listed): return False
    return True

def judge(case):
    embedded, live = case["embedded"], case["live"]
    if case["kind"] == "capacity-policy":
        return "hostCapacity" in embedded and "hostCapacity" in live and conforms(embedded["hostCapacity"], live["hostCapacity"])
    a, b = ledger(embedded), ledger(live)
    return a is not None and b is not None and compatible_reading(a, b)

if __name__ == "__main__":
    for case in json.load(open(os.path.join(HERE, "🔣️.json"), encoding="utf8"))["cases"]:
        print(json.dumps({"name": case["name"], "compatible": judge(case)}))

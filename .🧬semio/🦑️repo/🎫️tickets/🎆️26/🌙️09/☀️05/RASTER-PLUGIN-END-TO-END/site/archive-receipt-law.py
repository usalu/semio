from pathlib import Path
import json

law = json.loads(Path(__file__).with_suffix(".json").read_text())

def state(document, revision, saved):
    return {"document": document, "head": revision, "base": revision, "saved": saved, "pending": 0, "receipts": {}, "intents": {}}

def apply(s, e):
    kind = e["type"]
    if kind == "replace":
        return state(e["document"], e["revision"], e["saved"])
    if e["document"] != s["document"]:
        return s
    if kind == "prepare":
        assert e["operation"] not in s["intents"]
        s["intents"][e["operation"]] = e["growth"]
    elif kind == "cancel":
        del s["intents"][e["operation"]]
    elif kind == "commit":
        key = e["receipt"]
        value = (e["operation"], e["before"], e["after"], e["growth"])
        if key in s["receipts"]:
            assert s["receipts"][key] == value
            return s
        assert e["before"] == s["head"] and e["after"] == e["before"] + 1
        assert s["intents"].pop(e["operation"]) == e["growth"]
        s["receipts"][key] = value
        s["head"] = e["after"]
        s["pending"] += e["growth"]
    elif kind == "measure":
        revision = e["revision"]
        assert revision <= s["head"]
        if revision > s["base"]:
            s["base"] = revision
            s["saved"] = e["bytes"]
            s["pending"] = sum(v[3] for v in s["receipts"].values() if v[2] > revision)
        elif revision == s["base"]:
            assert s["saved"] == e["bytes"]
    else:
        raise AssertionError(kind)
    return s

def oracle(steps):
    initial = law["initial"]
    active = initial["document"]
    base_revision, saved = initial["revision"], initial["saved"]
    commits = {}
    for e in steps:
        if e["type"] == "replace":
            active = e["document"]
            base_revision, saved = e["revision"], e["saved"]
            commits = {}
        elif e["document"] == active:
            if e["type"] == "commit":
                commits.setdefault(e["receipt"], (e["after"], e["growth"]))
            elif e["type"] == "measure" and e["revision"] > base_revision:
                base_revision, saved = e["revision"], e["bytes"]
    return saved + sum(growth for revision, growth in commits.values() if revision > base_revision)

s = state(**law["initial"])
for i, event in enumerate(law["steps"]):
    s = apply(s, event)
    actual = s["saved"] + s["pending"]
    expected = event["expected"]
    assert actual == expected == oracle(law["steps"][:i + 1]), (i, event, actual)
print(f"{len(law['steps'])} receipt and epoch observations passed")

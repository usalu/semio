"""🧮 Aligns the EN 1991 mutation catalogue, fixture directories and manifest with KINDS and the leaf descriptors (source of truth).

Usage: sync-en1991-mutation-catalog.py [--write]
"""
import json, os, re, sys

ROOT = "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏋️en1991/🏅️standards/🔖️1/🪆️subsets/✳️any"
ORACLES = f"{ROOT}/🔮️oracles/🔣️.json"
LEAVES = f"{ROOT}/🧬️schema/🧬️mutations"
FIXTURES = f"{ROOT}/🧪️tests/🧫️fixtures/🧬️mutations"
FEATURE = f"{ROOT}/🧪️tests/🏋️mutate-en1991-1/🥒️.feature"
write = "--write" in sys.argv

kinds = re.findall(r'"([^"]+)"', re.search(r"pub const KINDS[^=]*=\s*&?\[(.*?)\];", open(f"{LEAVES}/🦀️.rs").read(), re.S).group(1))
leaf = {}
for name in os.listdir(LEAVES):
    path = f"{LEAVES}/{name}/🔣️.json"
    if os.path.isfile(path):
        d = json.load(open(path))
        leaf[d["semanticKind"]] = (name, d)
missing = [k for k in kinds if k not in leaf]
assert not missing, missing

doc = json.load(open(ORACLES))
catalog = doc["mutationCatalogs"][0]
renames, rewrites = [], {}
for vector in catalog["vectors"]:
    kind = vector["mutationId"]
    source = leaf[kind][0]
    if vector["sourceMutationDirectoryName"] != source:
        raise SystemExit(f"source directory drift for {kind}")
    if vector["mutationDirectoryName"] != source:
        renames.append((vector["mutationDirectoryName"], source))
        rewrites[vector["mutationDirectoryName"]] = source
        vector["mutationDirectoryName"] = source
for old, new in renames:
    print("rename fixture", old, "->", new)
    if write:
        os.rename(f"{FIXTURES}/{old}", f"{FIXTURES}/{new}")
assert [v["mutationId"] for v in catalog["vectors"]] == kinds == catalog["kinds"]

template = doc["mutationManifests"][-1]
entries = []
for kind in kinds:
    d = leaf[kind][1]
    entries.append({"id": kind, "capability": catalog["capability"], "payloadSchema": d["payloadSchema"], "outcomes": d["outcomeClasses"], "productionDispatch": {"operation": kind, "bridgeVersion": 1, "variant": d["aggregateVariant"]}, "oracleRequirements": [{"capability": catalog["capability"], "qualifyingKind": "verified-native-second-implementation"}]})
existing = {e["id"]: e for m in doc["mutationManifests"] for e in m["mutations"]}
drift = [k for k in kinds if k in existing and existing[k] != next(e for e in entries if e["id"] == k)]
print("manifests before", [len(m["mutations"]) for m in doc["mutationManifests"]], "kinds", len(kinds), "entry drift", drift[:10], len(drift))
manifest = {k: v for k, v in template.items() if k != "mutations"}
manifest["mutations"] = entries
doc["mutationManifests"] = [manifest]

if write:
    json.dump(doc, open(ORACLES, "w"), ensure_ascii=False, indent=2)
    text = open(FEATURE).read()
    for old, new in rewrites.items():
        text = text.replace(f"| {old} |", f"| {new} |")
    open(FEATURE, "w").write(text)

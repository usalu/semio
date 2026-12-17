"""🧮 Aligns one artifact's mutation catalogue, fixture directories, feature rows and manifest with its KINDS and leaf descriptors (source of truth).

Usage: sync-mutation-catalog.py <subset-root> [--write] [--partial]
--partial tolerates kinds without a catalogue vector and lists them.
Generalizes sync-en1991-mutation-catalog.py: capability, catalogue and feature file are derived from the subset root.
"""
import json, os, re, sys

args = [a for a in sys.argv[1:] if not a.startswith("--")]
ROOT = args[0].rstrip("/")
write = "--write" in sys.argv
partial = "--partial" in sys.argv
ORACLES = f"{ROOT}/🔮️oracles/🔣️.json"
LEAVES = f"{ROOT}/🧬️schema/🧬️mutations"
FIXTURES = f"{ROOT}/🧪️tests/🧫️fixtures/🧬️mutations"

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
assert len(doc["mutationCatalogs"]) == 1, "one catalogue expected"
catalog = doc["mutationCatalogs"][0]
by_id = {v["mutationId"]: v for v in catalog["vectors"]}
absent = [k for k in kinds if k not in by_id]
print("kinds without catalogue vector:", len(absent))
witness = {}
for k in absent:
    name = leaf[k][0]
    if os.path.isdir(f"{FIXTURES}/{name}/🧾️wire-witness/🦠️mutation") and [s for s in os.listdir(f"{FIXTURES}/{name}")] == ["🧾️wire-witness"]:
        witness[k] = {"mutationId": k, "sourceMutationDirectoryName": name, "mutationDirectoryName": name, "scenarios": [{"id": "wire-witness", "directoryName": "🧾️wire-witness"}]}
print("registered existing wire witnesses:", len(witness))
by_id.update(witness)
absent = [k for k in absent if k not in witness]
print("kinds without any fixture:", len(absent), absent)
catalog["vectors"] = [by_id[k] for k in kinds if k in by_id]
catalog["kinds"] = kinds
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
for v in catalog["vectors"]:
    for s in v["scenarios"]:
        assert not os.path.isdir(FIXTURES) or any(os.path.isdir(f"{FIXTURES}/{n}/{s['directoryName']}") for n in (v["mutationDirectoryName"], *(o for o, n in renames if n == v["mutationDirectoryName"]))), v["mutationId"]

entries = []
for kind in kinds:
    d = leaf[kind][1]
    entries.append({"id": kind, "capability": catalog["capability"], "payloadSchema": d["payloadSchema"], "outcomes": d["outcomeClasses"], "productionDispatch": {"operation": kind, "bridgeVersion": 1, "variant": d["aggregateVariant"]}, "oracleRequirements": [{"capability": catalog["capability"], "qualifyingKind": "verified-native-second-implementation"}]})
existing = {e["id"]: e for m in doc["mutationManifests"] for e in m["mutations"]}
drift = [k for k in kinds if k in existing and existing[k] != next(e for e in entries if e["id"] == k)]
print("manifests before", [len(m["mutations"]) for m in doc["mutationManifests"]], "kinds", len(kinds), "entry drift", drift[:10], len(drift), "new", len([k for k in kinds if k not in existing]))
manifest = {k: v for k, v in doc["mutationManifests"][-1].items() if k != "mutations"}
manifest["mutations"] = entries
doc["mutationManifests"] = [manifest]

if write:
    json.dump(doc, open(ORACLES, "w"), ensure_ascii=False, indent=2)
    patterns = [(re.compile(r"(?<![\w-])" + re.escape(o) + r"(?![\w-])"), n) for o, n in rewrites.items()]
    for base, dirs, files in os.walk(f"{ROOT}/🧪️tests"):
        dirs[:] = [d for d in dirs if d not in ("🧫️fixtures", "node_modules", "target", "__pycache__")]
        for f in files:
            path = f"{base}/{f}"
            try:
                text = open(path, encoding="utf8").read()
            except (UnicodeDecodeError, OSError):
                continue
            new_text = text
            for pat, n in patterns:
                new_text = pat.sub(n, new_text)
            if new_text != text:
                print("rewrite", path[len(ROOT):])
                open(path, "w", encoding="utf8").write(new_text)

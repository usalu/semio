#!/usr/bin/env python3
"""Compares the targets of the native sealed generation (show project --json) with the TypeScript owner-harness dump on inputs, outputs, cache and cache decision."""
import json, subprocess, sys, re, os
REPO = os.environ.get("REPO_BIN", "/private/tmp/claude-501/s/488466868768/scratchpad/t/debug/repo")
dump = json.load(open(sys.argv[1]))
FIELDS = ("inputs", "outputs", "cache", "dependsOn", "parallelism", "continuous", "defaultConfiguration")
def unported(item):
    if isinstance(item, str) and re.fullmatch(r"commandSources\d+", item): return True
    if isinstance(item, dict) and isinstance(item.get("env"), str) and item["env"].startswith("SEMIO_CARGO_LOCK_"): return True
    if isinstance(item, str) and item.endswith(".config/nextest.toml"): return True
    return False
def decision(t): return (t.get("metadata") or {}).get("semio", {}).get("cache")
rows = []
for root, entry in dump.items():
    project = entry.get("project")
    if not project: continue
    name = project["name"]
    out = subprocess.run([REPO, "show", "project", name, "--graph-policy=current", "--json"], capture_output=True, text=True)
    try: native = json.loads(out.stdout)
    except Exception: rows.append((name, "-", "no-native-project", "")); continue
    for target, ts in project["targets"].items():
        nt = native["targets"].get(target)
        if nt is None: rows.append((name, target, "missing-in-native", "")); continue
        strict = all(ts.get(f) == nt.get(f) for f in FIELDS) and decision(ts) == decision(nt)
        tsi = [i for i in ts.get("inputs") or [] if not unported(i)]
        modulo = tsi == (nt.get("inputs") or []) and ts.get("outputs") == nt.get("outputs") and decision(ts) == decision(nt)
        status = "exact" if strict else "exact-modulo-unported" if modulo else "differs"
        detail = ""
        if status == "differs":
            detail = "; ".join(f"{f}: ts={json.dumps(ts.get(f), ensure_ascii=False)[:160]} native={json.dumps(nt.get(f), ensure_ascii=False)[:160]}" for f in FIELDS if ts.get(f) != nt.get(f) and not (f in ("inputs", "cache") and False))
            if decision(ts) != decision(nt): detail += f"; decision ts={decision(ts)} native={decision(nt)}"
        rows.append((name, target, status, detail))
    for target in native["targets"]:
        if target not in project["targets"]: rows.append((name, target, "extra-in-native", ""))
from collections import Counter
print(Counter(r[2] for r in rows))
for r in rows:
    if r[2] not in ("exact",): print("|".join(str(x) for x in r))

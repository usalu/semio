#!/usr/bin/env python3
"""🧩️ Type-checks named groups of files one group at a time under a memory cap: typecheck-groups.py <ticket> <group>=<substring,...> ..."""
import json, subprocess, sys, os
ticket, groups = sys.argv[1], sys.argv[2:]
config = json.load(open(ticket + "/typecheck-changed.tsconfig.json"))
files = config["files"]
for group in groups:
    name, keys = group.split("=", 1)
    config["files"] = [f for f in files if any(k in f for k in keys.split(","))]
    path = f"{ticket}/🗑️generated/tsconfig-{name}.json"
    deeper = {**config, "extends": "../" + config["extends"], "files": ["../" + f for f in config["files"]]}
    json.dump(deeper, open(path, "w"), ensure_ascii=False)
    run = subprocess.run(["node_modules/.bin/tsc", "-p", path], capture_output=True, text=True, env={**os.environ, "NODE_OPTIONS": "--max-old-space-size=1450"})
    out = run.stdout
    open(f"{ticket}/🗑️generated/tsc-{name}.log", "w").write(out + run.stderr)
    print(name, len(config["files"]), "files", "exit", run.returncode, "OOM" if "out of memory" in run.stderr else f"{out.count('error TS')} errors")

"""🧾 Compares recorded cargo metadata with the manifests on disk and prints packages whose library root, workspace edges or features differ."""
import json, os, sys, time
try: import tomllib
except ModuleNotFoundError: from pip._vendor import tomli as tomllib
KINDS = {"dependencies": "normal", "dev-dependencies": "dev", "build-dependencies": "build"}
def current(path):
    data = tomllib.loads(open(path, encoding="utf8").read())
    edges = set()
    for table in [data, *data.get("target", {}).values()]:
        for key, kind in KINDS.items():
            edges |= {(row.get("package", name) if isinstance(row, dict) else name, kind) for name, row in table.get(key, {}).items()}
    return os.path.normpath(os.path.join(os.path.dirname(path), data.get("lib", {}).get("path", "src/lib.rs"))), edges, data.get("features", {})
for package in sorted(json.load(open(sys.argv[1], encoding="utf8"))["packages"], key=lambda row: row["name"]):
    if package["source"]: continue
    path = package["manifest_path"]
    if not os.path.isfile(path): print("ABSENT", package["name"]); continue
    root, edges, features = current(path)
    recorded = {(row["name"], row["kind"] or "normal") for row in package["dependencies"]}
    roots = {os.path.normpath(target["src_path"]) for target in package["targets"] if {"lib", "rlib", "cdylib", "proc-macro"} & set(target["kind"])}
    kept = {name: value for name, value in package["features"].items() if value != [f"dep:{name}"]}
    lines = [f"  root {sorted(roots)} -> {root}"] if roots and root not in roots else []
    lines += [f"  lost {row}" for row in sorted(recorded - edges)] + [f"  gained {row}" for row in sorted(edges - recorded)]
    if kept != {name: value for name, value in features.items() if value != [f"dep:{name}"]}: lines.append(f"  features {kept} -> {features}")
    if lines: print(package["name"], f"{os.path.relpath(path)} @{time.strftime('%d %H:%M:%S', time.localtime(os.path.getmtime(path)))}", *lines, sep="\n")

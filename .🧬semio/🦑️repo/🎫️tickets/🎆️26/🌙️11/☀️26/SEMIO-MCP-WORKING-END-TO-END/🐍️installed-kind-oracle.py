"""🔬️ Independent oracle (Python json only): the owners of a schema among the editor apps of committed descriptors, where a kind whose id is another app's own dialect kind is consumed, not owned. Usage: python3 🐍️installed-kind-oracle.py"""
import json, os
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, *[".."] * 7))
FIX = os.path.join(ROOT, "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧪️tests/🧫️fixtures/installed-kind-owners.json")
fixture = json.load(open(FIX)); failed = 0
for row in fixture["owners"]:
    owners = set()
    for path in fixture["descriptors"]:
        manifest = json.load(open(os.path.join(ROOT, path, "🔣️.json")))["manifest"]
        dialects = {app["dialect"]["artifactKind"] for app in manifest["apps"]}
        for app in manifest["apps"]:
            if app["role"] != "editor": continue
            schemas = {app["dialect"]["artifactKind"], app["io"]["artifactSchema"]}
            schemas |= {k["schema"] for k in app.get("artifactKinds", []) if k["id"] == app["dialect"]["artifactKind"] or k["id"] not in dialects}
            if row["schema"] in schemas: owners.add((manifest["pluginId"], app["id"]))
    ok = owners == {tuple(o) for o in row["owners"]}; failed += not ok
    print("ok  " if ok else "FAIL", row["id"], sorted(owners))
print(len(fixture["owners"]), "rows,", failed, "failed"); raise SystemExit(1 if failed else 0)

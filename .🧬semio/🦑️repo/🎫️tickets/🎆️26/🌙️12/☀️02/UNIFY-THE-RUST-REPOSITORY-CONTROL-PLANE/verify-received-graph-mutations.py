import hashlib
import json
import pathlib
import sys

manifest_file, manifest_key, plan_file, plan_key = sys.argv[1:5]

def read_bound(path, digest):
    data = pathlib.Path(path).read_bytes()
    if hashlib.sha256(data).hexdigest() != digest:
        raise ValueError(f"Unexpected immutable content {path}")
    return json.loads(data)

manifest = read_bound(manifest_file, manifest_key)
graph = read_bound(plan_file, plan_key)["graph"]
roots = {value["root"] for value in graph["projects"].values()} - {"."}
named = set()
def find_declared(value):
    if isinstance(value, dict):
        for row in value.values():
            find_declared(row)
    if isinstance(value, list):
        for row in value:
            find_declared(row)
    if isinstance(value, str) and value.startswith("{workspaceRoot}/") and not any(char in value for char in "*?["):
        named.add(value.removeprefix("{workspaceRoot}/"))

find_declared(graph)
rows = []
adjacent = read_bound(*sys.argv[5:7]) if len(sys.argv) > 5 else None
next_inputs = adjacent["lockfiles"] | adjacent["files"] if adjacent else None
edge_sources = {edge["sourceFile"] for edge in graph["dependencies"] if "sourceFile" in edge}
for name, original in (manifest["lockfiles"] | manifest["files"]).items():
    path = pathlib.Path(name)
    if next_inputs is not None:
        live = next_inputs.get(name)
        stable_link = bool(original and original.startswith("link:") and live == original)
    else:
        stable_link = False
        try:
            if path.is_file():
                with path.open("rb") as source:
                    live = hashlib.file_digest(source, "sha256").hexdigest()
            else:
                live = None
        except OSError:
            live = None
    if live != original or stable_link:
        rows.append({"path": name,
                     "projectRoot": any(str(owner) in roots for owner in [path, *path.parents]),
                     "explicitDeclaredPath": name in named,
                     "dependencyEdgeSource": name in edge_sources,
                     "manifestLock": name in manifest["lockfiles"],
                     "stableLinkWrongFingerprint": stable_link,
                     "before": original, "after": live})
rows.sort(key=lambda row: row["path"].encode())
print(json.dumps({"manifest": manifest_key, "plan": plan_key,
                  "selection": graph["admission"]["selection"],
                  "roots": sorted(roots), "changed": rows}, ensure_ascii=False))

from pathlib import Path
import json
import sys

held, checkout = map(Path, sys.argv[1:3])
schema_path = Path("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json")
repo = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules")
policy_path = repo / "📚️library/🏗️build/🔣️policy.json"
catalogue_path = repo / "⌨️cli/🧭️repo-cli/🌳️command-tree/root.json"

def read(root, rel):
    return json.loads((root / rel).read_text())

def strip(node, named=False):
    if isinstance(node, dict):
        annotations = {"description", "title", "$comment"}
        names = {"properties", "patternProperties", "definitions", "$defs", "dependencies"}
        data = {"const", "enum", "default", "examples"}
        return {key: value if not named and key in data else strip(value, not named and key in names)
                for key, value in node.items() if named or key not in annotations}
    if isinstance(node, list):
        return [strip(value) for value in node]
    return node

def pointer(document, ref):
    for part in ref.removeprefix("/").split("/"):
        document = document[part.replace("~1", "/").replace("~0", "~")]
    return document

def policy_kind(node):
    if type(node) in (float, int):
        return "number"
    return type(node).__name__

def policy_drift(before, after, path=()):
    if policy_kind(before) != policy_kind(after):
        return ["/".join(path)]
    if isinstance(before, dict):
        return [issue for key, value in before.items()
                for issue in (policy_drift(value, after[key], (*path, key)) if key in after else ["/".join((*path, key))])]
    return []

before = read(held, schema_path)
after = read(checkout, schema_path)
old_parts, new_parts = before["x-contract"], after["x-contract"]
changed = [key for key in dict.fromkeys(old_parts + new_parts)
           if key not in old_parts or key not in new_parts or strip(pointer(before, key)) != strip(pointer(after, key))]
policy = policy_drift(read(held, policy_path)["hostCapacity"], read(checkout, policy_path)["hostCapacity"])
catalogue = read(held, catalogue_path)
replica = next(row for row in catalogue if row["usage"].split()[0] == "replica")
replica_commands = {row["usage"].split()[0] for row in replica["children"]}
print(json.dumps({"sameDeclaration": old_parts == new_parts, "changedDefinitions": changed,
                  "incompatiblePolicyFields": policy,
                  "containsReplicaRestore": "restore" in replica_commands,
                  "containsReplicaIntend": "intend" in replica_commands}, ensure_ascii=False))

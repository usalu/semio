"""📦️ Prints the packages of a workspace, dependencies first. Usage: packages.py <workspace Cargo.toml>"""
import os, sys
from pip._vendor import tomli

read = lambda path: tomli.loads(open(path, encoding="utf8").read())
root = os.path.dirname(sys.argv[1])
workspace = read(sys.argv[1])
members = {os.path.normpath(os.path.join(root, member)): read(os.path.join(root, member, "Cargo.toml")) for member in workspace["workspace"]["members"]}
if "package" in workspace:
    members[os.path.normpath(root)] = workspace
shared = workspace["workspace"].get("dependencies", {})
order = []

def visit(folder):
    if folder not in members or folder in order or folder in active:
        return
    active.add(folder)
    for table in ("dependencies", "dev-dependencies"):
        for name, spec in members[folder].get(table, {}).items():
            if isinstance(spec, dict):
                base, entry = (root, shared.get(name)) if spec.get("workspace") else (folder, spec)
                if isinstance(entry, dict) and "path" in entry:
                    visit(os.path.normpath(os.path.join(base, entry["path"])))
    order.append(folder)

active = set()
for folder in members:
    visit(folder)
print("\n".join(members[folder]["package"]["name"] for folder in order))

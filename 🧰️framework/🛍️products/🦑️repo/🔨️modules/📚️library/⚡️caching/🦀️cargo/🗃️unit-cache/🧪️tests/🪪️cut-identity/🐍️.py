"""🪪️ Independent oracle for Cargo's crate identity of path packages: Cargo hashes a path package by its location relative to the workspace root when the package lies below that root and by its absolute path otherwise (`SourceId::stable_hash`), so two checkouts of identical content give identical `-C metadata` exactly when no path package lies outside the workspace root or the root is spelled through one stable alias.
usage: python3 -I 🐍️.py <fixture.json>   prints layout name -> whether Cargo's metadata is equal across the cuts"""
import json, os, sys

fixture = json.load(open(sys.argv[1]))
answer = {}
for name, layout in fixture["layouts"].items():
    outside = [package for package in layout["outsidePackages"] if os.path.relpath(package, layout["workspaceRoot"]).startswith("..")]
    answer[name] = not outside or "alias" in layout
print(json.dumps(answer, sort_keys=True))

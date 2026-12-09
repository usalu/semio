#!/usr/bin/env python3
"""🐍️ Independent oracle of the Cargo members a workspace manifest names; it shares no code with `🟦️.ts`.
usage: 🐍️.py <folder>     print the sorted member directories (folders with a Cargo.toml) as JSON."""
import fnmatch, json, os, sys, tomllib

def main(folder):
    with open(os.path.join(folder, "Cargo.toml"), "rb") as handle:
        members = tomllib.load(handle).get("workspace", {}).get("members", [])
    found = set()
    for member in members:
        if any(c in member for c in "*?[{"):
            for directory, names, _ in os.walk(folder):
                names[:] = [n for n in names if not n.startswith(".") and n not in ("node_modules", "target", "dist", "build")]
                for name in names:
                    path = os.path.relpath(os.path.join(directory, name), folder).replace(os.sep, "/")
                    if fnmatch.fnmatchcase(path, member.replace("**/", "*").replace("**", "*")) and os.path.exists(os.path.join(folder, path, "Cargo.toml")):
                        found.add(path)
        elif os.path.exists(os.path.join(folder, member, "Cargo.toml")):
            found.add(member.rstrip("/"))
    print(json.dumps(sorted(found), ensure_ascii=False))

main(sys.argv[1])

"""🗝️ Lists (and with --fix adds) dependencies that packages inherit but their workspace does not define, and path dependencies whose manifest is absent: missing-workspace-keys.py [--fix]"""
import os
import subprocess
import sys
import tomllib

paths = subprocess.run(["find", "Cargo.toml", "🧰️framework", "✏️s", "🌎️hub", "-name", "node_modules", "-prune", "-o", "-name", "target", "-prune", "-o", "-name", "Cargo.toml", "-print"], capture_output=True, text=True).stdout.splitlines()
data = {}
for path in paths:
    try:
        data[path] = tomllib.load(open(path, "rb"))
    except (OSError, tomllib.TOMLDecodeError) as error:
        print("unreadable", path, error)
home = {m["package"]["name"]: os.path.dirname(p) for p, m in data.items() if "package" in m}
absent, missing = {}, {}
for path, manifest in data.items():
    if "package" not in manifest:
        continue
    folder = os.path.dirname(path)
    root = manifest["package"].get("workspace")
    if isinstance(root, str):
        workspace = os.path.normpath(os.path.join(folder, root, "Cargo.toml"))
    else:
        workspace, up = path if "workspace" in manifest else None, os.path.dirname(folder)
        while workspace is None:
            candidate = os.path.join(up, "Cargo.toml")
            if "workspace" in data.get(candidate, {}):
                workspace = candidate
            elif not up:
                break
            up = os.path.dirname(up)
    defined = data.get(workspace, {}).get("workspace", {}).get("dependencies", {})
    for table in [manifest, *manifest.get("target", {}).values()]:
        for kind in ("dependencies", "dev-dependencies", "build-dependencies"):
            for name, value in table.get(kind, {}).items():
                if not isinstance(value, dict):
                    continue
                if value.get("workspace") and name not in defined:
                    missing.setdefault(workspace, {}).setdefault(name, path)
                if "path" in value and not os.path.exists(os.path.join(folder, value["path"], "Cargo.toml")):
                    absent.setdefault(os.path.normpath(os.path.join(folder, value["path"])), path)
for workspace, names in missing.items():
    for name, user in names.items():
        print("key", name, "in", workspace, "for", user)
        if "--fix" in sys.argv and workspace and name in home:
            open(workspace, "a").write(f'\n[workspace.dependencies.{name}]\npath = "{os.path.relpath(home[name], os.path.dirname(workspace) or ".")}"\n')
for target, user in absent.items():
    print("absent", target, "for", user)
print(sum(map(len, missing.values())), "missing keys,", len(absent), "absent crates")

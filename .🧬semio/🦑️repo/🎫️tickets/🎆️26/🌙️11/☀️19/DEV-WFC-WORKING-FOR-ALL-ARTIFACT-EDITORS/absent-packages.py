"""📦 Lists path packages that manifests name but that do not exist here, across all workspaces, inherited dependencies included. Usage: python3 absent-packages.py"""
import os, re, subprocess

listed = subprocess.run(["git", "ls-files", "-z", "-co", "--exclude-standard", "--", "*Cargo.toml"], capture_output=True).stdout.decode().split("\0")
absent = {}
for manifest in filter(os.path.exists, (path for path in listed if path and not path.startswith("."))):
    folder = os.path.dirname(manifest)
    for path in re.findall(r'\bpath\s*=\s*"([^"]+)"', open(manifest, encoding="utf-8").read()):
        target = os.path.normpath(os.path.join(folder, path))
        if not path.endswith(".rs") and not os.path.exists(os.path.join(target, "Cargo.toml")):
            absent.setdefault(target, []).append(manifest)
for target, users in sorted(absent.items()):
    print(target, "<-", len(users), users[0][-80:])

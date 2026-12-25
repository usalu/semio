"""🧩️ Gathers the nine Flow extension workspaces into one, so their components share every compiled framework crate and one lock file: one-extension-workspace.py <repository root>"""
import os, re, sys
root = os.path.join(sys.argv[1], "✏️s/🔌️plugins/🌊️flow/🧩️extensions")
names = sorted(name for name in os.listdir(root) if os.path.exists(f"{root}/{name}/Cargo.toml") and "[workspace]" in open(f"{root}/{name}/Cargo.toml").read())
assert len(names) == 9, names
members, dependencies, base = [], {}, None
for name in names:
    text = open(f"{root}/{name}/Cargo.toml").read()
    listed = re.search(r"members = \[(.*?)\]", text, re.S).group(1)
    members += [f"{name}/{path}" for path in re.findall(r'"(.*?)"', listed)]
    for key, body in re.findall(r"(?m)^\s*\[workspace\.dependencies\.([^\]]+)\]\n((?:(?!\s*\[).*\n?)*)", text):
        body = re.sub(r'path = "\.\./', 'path = "', body)
        assert dependencies.setdefault(key, body) == body, key
    if name.endswith("list"): base = text
for name in names:
    for folder, below, files in os.walk(f"{root}/{name}"):
        below[:] = [entry for entry in below if entry not in ("node_modules", "target")]
        if "Cargo.toml" in files and folder != f"{root}/{name}":
            path = f"{folder}/Cargo.toml"; text = open(path).read()
            old = re.search(r'(?m)^workspace = "([./]+)"$', text)
            if old and os.path.normpath(f"{folder}/{old.group(1)}") == os.path.normpath(f"{root}/{name}"):
                open(path, "w").write(text.replace(old.group(0), f'workspace = "../{old.group(1)}"', 1))
    os.remove(f"{root}/{name}/Cargo.toml")
    if os.path.exists(f"{root}/{name}/Cargo.lock"): os.rename(f"{root}/{name}/Cargo.lock", f"{root}/Cargo.lock") if name.endswith("brep") else os.remove(f"{root}/{name}/Cargo.lock")
merged = re.sub(r"members = \[.*?\]", lambda _: "members = [\n" + "".join(f'    "{member}",\n' for member in members) + "]", base, count=1, flags=re.S)
merged = merged.rstrip("\n") + "\n" + "".join(f"\n[workspace.dependencies.{key}]\n{body.strip()}\n" for key, body in sorted(dependencies.items()))
if dependencies: merged = re.sub(r"(?m)^dependencies = \{ \}\n", "", merged)
open(f"{root}/Cargo.toml", "w").write(merged)
print(len(members), "members,", len(dependencies), "dependencies")

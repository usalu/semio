"""Adds the third-party test oracles to both FEM io crates and checks that every declared dependency of the two workspaces resolves."""
import os, re
os.chdir("/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts")
ORACLES = {"calamine": 'version = "0.36.1"\ndefault-features = false', "zip": 'version = "6"\ndefault-features = false\nfeatures = [ "deflate" ]', "dxf": 'version = "0.6"'}
for artifact in ["◻️2d", "🧊️3d"]:
    workspace = f"{artifact}/Cargo.toml"
    package = f"{artifact}/🏅️standards/🔖️1/🪆️subsets/🌐️any/🚪️io/📦️packages/🦀️rust/Cargo.toml"
    ws = open(workspace).read()
    for name, spec in ORACLES.items():
        if f"[workspace.dependencies.{name}]" not in ws:
            ws = ws.replace("[workspace.lints.rust]", f"[workspace.dependencies.{name}]\n{spec}\n\n[workspace.lints.rust]", 1)
    open(workspace, "w").write(ws)
    pk = open(package).read()
    head, tail = pk.split("[dev-dependencies]\n", 1)
    for name in ["calamine", "dxf", "serde_json", "zip"]:
        if not any(line.startswith(f"{name} = ") for line in tail.splitlines()):
            tail = f"{name} = {{ workspace = true }}\n" + tail
    open(package, "w").write(head + "[dev-dependencies]\n" + tail)

    ws = open(workspace).read()
    declared = set(re.findall(r"^\[workspace\.dependencies\.([\w-]+)\]", ws, re.M))
    for name, path in re.findall(r'^\[workspace\.dependencies\.([\w-]+)\]\npath = "([^"]+)"', ws, re.M):
        if not os.path.isfile(os.path.join(artifact, path, "Cargo.toml")):
            print("missing path", artifact, name)
    members = re.findall(r'^\s+"([^"*]+)",$', ws[ws.index("members = ["):ws.index("exclude = [")], re.M)
    for member in members:
        manifest = os.path.join(artifact, member, "Cargo.toml")
        for line in open(manifest):
            name = line.split("=")[0].strip()
            if re.match(r"[\w-]+ = \{ workspace = true", line) and name not in declared:
                print("undeclared", manifest, name)
            found = re.search(r'path = "([^"]+)"', line)
            if "{" in line and found and not os.path.isfile(os.path.join(artifact, member, found.group(1), "Cargo.toml")):
                print("missing path", manifest, name)
    print(artifact, len(members), "members checked")

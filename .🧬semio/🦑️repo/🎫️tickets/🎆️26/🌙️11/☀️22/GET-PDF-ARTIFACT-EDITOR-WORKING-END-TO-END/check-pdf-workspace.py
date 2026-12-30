# Checks the PDF workspace before a lock refresh: path dependencies have manifests, crates on disk are members, workspace paths resolve, packages are locked.
import glob, os, re
base = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf"
top = open(base + "/Cargo.toml", encoding="utf-8").read()
lock = open(base + "/Cargo.lock", encoding="utf-8").read()
members = set(os.path.normpath(os.path.join(base, m)) for m in re.findall(r'"([^"]+)"', re.search(r"^members\s*=\s*\[(.*?)\]", top, re.S | re.M).group(1)))
problems = []
for manifest in glob.glob(base + "/**/Cargo.toml", recursive=True):
    folder = os.path.normpath(os.path.dirname(manifest))
    text = open(manifest, encoding="utf-8").read()
    if manifest == base + "/Cargo.toml":
        continue
    owner = re.search(r'^workspace = "([^"]+)"', text, re.M)
    owner = os.path.normpath(os.path.join(folder, owner.group(1))) if owner else None
    name = re.search(r'^name = "([^"]+)"', text, re.M)
    if folder in members and owner != os.path.normpath(base):
        problems.append("member with wrong workspace path: " + folder)
    if owner == os.path.normpath(base) and folder not in members:
        problems.append("not a member: " + folder)
    if folder in members and name and '"%s"' % name.group(1) not in lock:
        problems.append("not locked: " + name.group(1))
    for path in re.findall(r'path = "([^"]+)"', text):
        if path.endswith(".rs"):
            continue
        target = os.path.normpath(os.path.join(folder, path))
        if not os.path.exists(target + "/Cargo.toml"):
            problems.append("missing manifest: %s -> %s" % (folder, target))
for member in members:
    if not os.path.exists(member + "/Cargo.toml"):
        problems.append("member without manifest: " + member)
print(len(members), "members")
print("\n".join(problems) or "consistent")

"""🔒️ Writes, without cargo, the lock entries of new path crates and the missing edges of existing ones, from their manifests. usage: python3 -I lock-new-packages-ccy-1224.py <root> <workspace>..."""
import glob, os, re, sys, tomllib
os.chdir(sys.argv[1])
manifests = {}
for top in ("🧰️framework", "✏️s", "🌎️hub"):
    for folder, folders, files in os.walk(top):
        folders[:] = [x for x in folders if x not in ("node_modules", "target", "dist", ".git", "🗑️generated")]
        if "Cargo.toml" in files:
            data = tomllib.load(open(folder + "/Cargo.toml", "rb"))
            if "package" in data:
                manifests.setdefault(data["package"]["name"], (folder, data))
def root_of(folder, data):
    at = os.path.normpath(os.path.join(folder, data["package"]["workspace"])) if data["package"].get("workspace") else folder
    while True:
        file = os.path.join(at, "Cargo.toml")
        if os.path.isfile(file):
            found = tomllib.load(open(file, "rb")).get("workspace")
            if found is not None:
                return found
        up = os.path.dirname(at) or "."
        if up == at:
            return {}
        at = up
def declared(folder, data, member):
    shared = root_of(folder, data).get("dependencies", {})
    for scope in [data] + list(data.get("target", {}).values()):
        for kind in ("dependencies", "build-dependencies", "dev-dependencies"):
            for key, value in scope.get(kind, {}).items():
                value = value if isinstance(value, dict) else {}
                common = shared.get(key, {}) if value.get("workspace") else {}
                common = common if isinstance(common, dict) else {}
                yield value.get("package") or common.get("package") or key, bool(value.get("optional")), kind == "dev-dependencies" and not member
for workspace in sys.argv[2:]:
    path = os.path.join(workspace, "Cargo.lock")
    blocks = re.split(r"(?=^\[\[package\]\]\n)", open(path, encoding="utf-8").read(), flags=re.M)
    name = lambda block: (re.search(r'^name = "([^"]+)"', block, re.M) or [None, None])[1]
    spelled = {}
    for block in blocks:
        for dependency in re.findall(r'^ "([^"]+)",$', block, re.M):
            spelled.setdefault(dependency.split()[0], dependency)
    top = tomllib.load(open(os.path.join(workspace, "Cargo.toml"), "rb")).get("workspace", {})
    members = {os.path.normpath(p) for m in top.get("members", []) for p in glob.glob(os.path.join(glob.escape(workspace), m))}
    present = {name(block) for block in blocks}
    wanted = [n for n, (folder, _) in manifests.items() if os.path.normpath(folder) in members and n not in present]
    present |= set(wanted)
    created, grown = 0, 0
    for n in sorted(wanted):
        folder, data = manifests[n]
        version = data["package"].get("version")
        version = version if isinstance(version, str) else root_of(folder, data).get("package", {}).get("version", "0.1.0")
        edges = sorted({spelled.get(d, d) for d, optional, skipped in declared(folder, data, True) if not skipped and (not optional or d in spelled)})
        block = f'[[package]]\nname = "{n}"\nversion = "{version}"\n' + ("dependencies = [\n" + "".join(f' "{e}",\n' for e in edges) + "]\n" if edges else "") + "\n"
        at = next((i for i, b in enumerate(blocks) if name(b) and name(b) > n), len(blocks))
        blocks.insert(at, block)
        created += 1
    for index, block in enumerate(blocks):
        n = name(block)
        if n not in manifests or n in wanted or "\nsource = " in block:
            continue
        folder, data = manifests[n]
        have = {d.split()[0] for d in re.findall(r'^ "([^"]+)",$', block, re.M)}
        need = {d for d, optional, skipped in declared(folder, data, os.path.normpath(folder) in members) if not optional and not skipped}
        if need - have:
            edges = sorted(set(re.findall(r'^ "([^"]+)",$', block, re.M)) | {spelled.get(d, d) for d in need - have}, key=str.split)
            listing = "dependencies = [\n" + "".join(f' "{e}",\n' for e in edges) + "]\n"
            blocks[index] = re.sub(r"dependencies = \[\n.*?\n\]\n", lambda _: listing, block, flags=re.S) if "dependencies = [" in block else block.rstrip("\n") + "\n" + listing + "\n"
            grown += 1
    text = "".join(blocks).rstrip("\n") + "\n"
    tomllib.loads(text)
    open(path, "w", encoding="utf-8").write(text)
    print(path[-30:], "created", created, "grown", grown)

import json, pathlib, tomllib

hub = pathlib.Path("🌎️hub")
root = hub / "🧩️compositions/📕️norm"
read = lambda p: tomllib.loads(p.read_text())
workspace = read(hub / "Cargo.toml")["workspace"]["members"]
old = [p for p in root.rglob("Cargo.toml") if "🧩️extensions" not in p.parts]
old_members = [p for p in workspace if p.startswith("🧩️compositions/📕️norm/") and "/🧩️extensions/" not in p]
pair = [root / "🧩️component/🔣️.json", root / "🧩️component/🛂️.descriptor.semio"]
errors = []
if old: errors.append("obsolete Cargo owners: " + str(len(old)))
if old_members: errors.append("obsolete workspace members: " + str(old_members))
if any(p.exists() for p in pair): errors.append("obsolete descriptor pair remains")
owners = json.loads((root / "🧩️composition/🔣️.json").read_text())["owners"]
families = [f for o in owners for f in o["families"]]
if len(families) != 15 or len(set(families)) != 15: errors.append("composition family projection invalid")
for owner in owners:
    extension = root / owner["root"]
    manifest = extension / "🧩️component/📦️packages/🦀️rust/Cargo.toml"
    data = read(manifest)
    if data["package"]["metadata"]["component"]["package"] != "semio:" + owner["id"]: errors.append("component identity " + owner["id"])
    if str(manifest.parent.relative_to(hub)) not in workspace: errors.append("missing component member " + owner["id"])
    for family in owner["families"]:
        for role in ("editor", "viewer"):
            name = "semio-hub-" + owner["id"] + "-" + family + "-" + role
            found = [p for p in extension.rglob("Cargo.toml") if read(p).get("package", {}).get("name") == name]
            if len(found) != 1 or str(found[0].parent.relative_to(hub)) not in workspace: errors.append("missing canonical owner " + name)
print("families", len(families), "extensions", len(owners), "errors", errors)
raise SystemExit(bool(errors))

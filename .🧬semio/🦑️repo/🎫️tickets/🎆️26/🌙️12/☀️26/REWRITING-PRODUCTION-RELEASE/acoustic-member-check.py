import pathlib, tomllib
root = pathlib.Path("✏️s/🔌️plugins/🔊️acoustic")
pkg = root / "🔨️modules/🧮️simulation/📦️packages/🦀️rust/Cargo.toml"
hub = pathlib.Path("🌎️hub/🧩️compositions/🔊️acoustic/🧩️component/📦️packages/🦀️rust/Cargo.toml")
load = lambda p: tomllib.loads(p.read_text())
sim = load(pkg)["package"]
assert sim["name"] == "semio-acoustic-simulation"
assert (pkg.parent / sim["workspace"]).resolve() == root.resolve()
assert (hub.parent / load(hub)["dependencies"][sim["name"]]["path"]).resolve() == pkg.parent.resolve()
manifest = root / "Cargo.toml"
assert manifest.exists(), "declared workspace missing"
workspace = load(manifest)["workspace"]
assert workspace["resolver"] == "2"
assert set(workspace["members"]) == {str(p.parent.relative_to(root)) for p in root.rglob("Cargo.toml") if p != manifest}
print("hub dependency, declared workspace, and all acoustic members agree")

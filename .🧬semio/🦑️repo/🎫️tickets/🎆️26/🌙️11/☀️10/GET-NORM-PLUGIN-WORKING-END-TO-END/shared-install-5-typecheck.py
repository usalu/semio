"""🔎️ Type check, without cargo, of the three shared crates that shared-install-5 changes: live-core (remedy law), visual-chrome (published nodes) and case-kit (dimension labels), each with its unit tests; the patched files come from the scratch copy, the rest from the frozen tree, the libraries from the build folder.
usage: shared-install-5-typecheck.py <ticket folder> <patched copy> <scratch folder> <patched file …>"""
import os, shutil, sys, tomllib

T, OVER, scratch, *PATCHED = sys.argv[1:]
source = open(T + "/norm-typecheck.py", encoding="utf-8").read().rstrip()
assert source.endswith("main()")
g = {"__file__": T + "/norm-typecheck.py", "__name__": "check"}
sys.argv = ["norm-typecheck.py", scratch, "en1995"]
exec(compile(source[: -len("main()")], "norm-typecheck.py", "exec"), g)
TREE, FROZEN = g["TREE"], g["FROZEN"]
PLUGIN = "✏️s/🔌️plugins/📕️norm"
APP = PLUGIN + "/📇️registry/🧬️contract/🖥️app-surface/"
CRATES = [APP + "🧲️live-core", APP + "🖼️visual-chrome", PLUGIN + "/🎬️structural-scene/🧰️projection-kit/🧱️case-kit"]
os.makedirs(g["OUT"])
for name in PATCHED:
    if os.path.isfile(os.path.join(OVER, name)):
        os.makedirs(os.path.dirname(os.path.join(TREE, name)), exist_ok=True)
        shutil.copy2(os.path.join(OVER, name), os.path.join(TREE, name))
for folder in CRATES:
    for name in (folder + "/📦️packages/🦀️rust/Cargo.toml", folder + "/🦀️.rs"):
        g["frozen"](name)
for marker in ("📋️build-owners.json", "📋️project.json", "🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🔣️mutation-authority.json"):
    g["frozen"](marker)
g["follow"]([os.path.relpath(os.path.join(d, f), TREE) for d, _, fs in os.walk(TREE) for f in fs])
workspace = tomllib.load(open(os.path.join(FROZEN, PLUGIN, "Cargo.toml"), "rb"))["workspace"]
crates = {}
for folder in CRATES:
    manifest = os.path.join(TREE, folder, "📦️packages/🦀️rust")
    crate = g["Crate"](manifest, tomllib.load(open(manifest + "/Cargo.toml", "rb")), workspace, os.path.join(TREE, PLUGIN))
    crates[crate.package] = crate
libraries = g["Libraries"]()
checker = g["Checker"](crates, libraries)
for package, crate in list(crates.items()):
    if checker.library(package):
        checker.compile(crate, "test", crate.name, crate.root)
for reason, names in checker.unchecked.items():
    print(f"NOT CHECKED, {reason}: {', '.join(names)}")
print(f"{len(checker.errors)} errors, {checker.targets} targets compiled; peak {checker.peak[0]} MB ({checker.peak[1]})")

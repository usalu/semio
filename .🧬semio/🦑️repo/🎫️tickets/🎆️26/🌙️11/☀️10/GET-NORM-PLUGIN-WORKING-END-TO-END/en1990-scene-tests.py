"""🎬️ Runs the unit tests of the EN 1990 scene crate from live without cargo, also when the build folder holds no EN 1990 library: norm-typecheck.py gathers the sources and chooses the shared libraries, the crates of the norm are compiled here to rlibs, then the tests are linked and run.
usage: repo capacity run --memory=2700 --cpu=1 -- .venv/bin/python -I -B en1990-scene-tests.py <empty scratch folder> [test filter …]; PROBE names a file of tests appended to the copy of the unit tests."""
import os, shutil, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
FILTER = sys.argv[2:]
sys.argv = ["norm-typecheck.py", sys.argv[1], "en1990"]
source = open(HERE + "/norm-typecheck.py", encoding="utf-8").read()
assert source.rstrip().endswith("\nmain()")
kit = {"__file__": HERE + "/norm-typecheck.py", "__name__": "norm_typecheck"}
source = source.rstrip()[: -len("main()")]
def swap(old, new):
    global source
    assert source.count(old) == 1, (source.count(old), old)
    source = source.replace(old, new)
swap('"--crate-type", "lib", "--emit", "metadata", "-o", out,', '*(["--crate-type", "rlib", "--emit", "link"] if kind == "lib" else []), "-C", "debuginfo=0", "-C", "codegen-units=16", "-o", out,')
swap('return self.library(crate.package)', 'raise SystemExit("no shared library in the build folder: " + crate.package)')
swap('out = f"{OUT}/lib{name}.rmeta" if kind == "lib" else f"{SCRATCH}/test-{name}.rmeta"', 'out = f"{OUT}/lib{name}.rlib" if kind == "lib" else f"{SCRATCH}/scene-tests"')
swap('self.state[package] = f"{OUT}/lib{crate.name}.rmeta" if', 'self.state[package] = f"{OUT}/lib{crate.name}.rlib" if')
swap('externs += ["--extern", f"{called}={file}"]', 'externs += [part for path in ([file] if own or not file.endswith(".rmeta") else [file, file[:-5] + "rlib"]) if os.path.isfile(path) for part in ("--extern", f"{called}={path}")]')
exec(compile(source, "norm-typecheck.py", "exec"), kit)

os.makedirs(kit["OUT"])
base = kit["gather"]()
tree = kit["TREE"]
for marker in ("📋️build-owners.json", "📋️project.json", "🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🔣️mutation-authority.json"): kit["frozen"](marker)
kit["follow"]([os.path.relpath(os.path.join(directory, file), tree) for directory, _, files in os.walk(tree) for file in files])
crates = kit["crates_of"](base)
crate = crates[kit["PREFIX"] + "-scene"]
shutil.copytree(os.path.normpath(crate.folder.replace(tree, kit["LIVE"], 1) + "/../../🔮️oracles"), os.path.normpath(crate.folder + "/../../🔮️oracles"), dirs_exist_ok=True)
tables = "✏️s/🔌️plugins/📕️norm/⚖️compliance/📜️annex-and-tables/"
for file in ("⚖️action-factors/🐍️.py", "🔖️ndp/🔣️.json"):
    os.makedirs(os.path.dirname(os.path.join(tree, tables + file)), exist_ok=True)
    shutil.copyfile(os.path.join(kit["FROZEN"], tables + file), os.path.join(tree, tables + file))
if probe := os.environ.get("PROBE"):
    with open(os.path.join(crate.folder, "../../🧪️tests/🔬️unit/🦀️.rs"), "a", encoding="utf-8") as file: file.write(open(probe, encoding="utf-8").read())
checker = kit["Checker"](crates, kit["Libraries"]())
if not checker.compile(crate, "test", crate.name, crate.root): sys.exit(f"not built: {checker.unchecked}")
print(f"built, peak {checker.peak[0]} MB ({checker.peak[1]})", flush=True)
sys.exit(subprocess.run([kit["SCRATCH"] + "/scene-tests", "--test-threads=1", *FILTER], cwd=crate.folder, env={"SEMIO_PYTHON": kit["LIVE"] + "/.venv/bin/python", **os.environ}).returncode)

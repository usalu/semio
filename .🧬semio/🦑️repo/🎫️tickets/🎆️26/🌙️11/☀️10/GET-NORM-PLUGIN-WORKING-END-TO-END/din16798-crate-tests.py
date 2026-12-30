"""🧪️ Runs the tests of one DIN EN 16798 crate from live without cargo; the way of en1990-scene-tests.py.
usage: .venv/bin/python -I -B din16798-crate-tests.py <empty scratch folder> <crate end: checks, scene, schema> [test filter …]
It waits while a norm run is starting (🗑️generated/run-starting younger than 8 minutes), only then books its memory (2,900 MB: linking the test program peaks at about 2,590 MB), and stops before its next rustc when a run starts meanwhile."""
import os, shutil, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))

def run_is_starting():
    try: return time.time() - os.path.getmtime(HERE + "/🗑️generated/run-starting") < 480
    except FileNotFoundError: return False

if os.environ.get("DIN16798_CRATE_TESTS") != "booked":
    while run_is_starting(): time.sleep(5)
    sys.exit(subprocess.run(["repo", "capacity", "run", "--memory=2900", "--cpu=1", "--language=en", "--", sys.executable, "-I", "-B", os.path.abspath(__file__), *sys.argv[1:]], env={**os.environ, "DIN16798_CRATE_TESTS": "booked"}, stdin=subprocess.DEVNULL).returncode)

def guard(event, args):
    if event == "subprocess.Popen" and "rustc" in str(args[0]) + str(args[1]) and run_is_starting(): raise SystemExit("stopped, no result: a norm run is starting; start again later")

sys.addaudithook(guard)
CRATE, FILTER = sys.argv[2], sys.argv[3:]
sys.argv = ["norm-typecheck.py", sys.argv[1], "din16798"]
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
crate = crates[kit["PREFIX"] + "-" + CRATE]
subset = "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any/"
for folder in ("🧪️tests", "🎬️scene/🧪️tests", "🎬️scene/🔮️oracles", "🧬️schema/📸️snapshot"): shutil.copytree(os.path.join(kit["LIVE"], subset + folder), os.path.join(tree, subset + folder), dirs_exist_ok=True)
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

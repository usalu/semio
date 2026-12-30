"""🧪️ Runs the unit tests of one ISO 16757 crate from live without cargo: the gathering and library choice of norm-typecheck.py, then rustc links against the rlibs of the build folder.
usage: repo capacity run --memory=<MB> --cpu=1 -- .venv/bin/python -I -B iso16757-crate-tests.py <scratch folder> <crate> [test filter]
Memory: book 2900, linking the test program peaks at 2825 MB. A folder of an earlier call keeps its libraries in `out`; delete those of changed crates.
Every ISO 16757 crate it needs is built from live, only the shared libraries come from the build folder; e.g. `scene` or `inferences`. The last line names the peak memory."""
import os, resource, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
NAME, FILTER = sys.argv[2], sys.argv[3:]
sys.argv = ["norm-typecheck.py", sys.argv[1], "iso16757"]
source = open(HERE + "/norm-typecheck.py").read()
assert source.rstrip().endswith("\nmain()")
kit = {"__file__": HERE + "/norm-typecheck.py", "__name__": "norm_typecheck"}
exec(compile(source.rstrip()[: -len("main()")], "norm-typecheck.py", "exec"), kit)

os.makedirs(kit["OUT"], exist_ok=True)
base = kit["gather"]()
tree = kit["TREE"]
kit["follow"]([os.path.relpath(os.path.join(directory, file), tree) for directory, _, files in os.walk(tree) for file in files])
crates = kit["crates_of"](base)
libraries = kit["Libraries"]()
libraries.chosen, libraries.names = {}, {}
libraries.library("semio-s-plugin-norm-structural-scene")
built = {}


def link(crate, test):
    """🔗️ Builds one crate, as a library or as its test program, and returns the file."""
    externs = []
    for key, use in crate.externs("test" if test else "lib").items():
        own = use["package"] in crates
        file = library(use["package"]) if own else libraries.library(use["package"])
        if not file: sys.exit("no library in the build folder: " + use["package"])
        files = [file] if own or file.endswith(".dylib") else [path for path in (file[:-5] + "rmeta", file[:-5] + "rlib") if os.path.isfile(path)]
        name = key.replace("-", "_") if use["renamed"] else crates[use["package"]].name if use["package"] in crates else os.path.basename(file)[3:].rsplit(".", 1)[0].rsplit("-", 1)[0]
        externs += [part for path in files for part in ("--extern", f"{name}={path}")]
    if not test and os.path.isfile(f"{kit['OUT']}/lib{crate.name}.rlib"): return f"{kit['OUT']}/lib{crate.name}.rlib"
    target = f"{kit['SCRATCH']}/{crate.name}-tests" if test else f"{kit['OUT']}/lib{crate.name}.rlib"
    kind = ["--test"] if test else ["--crate-type", "rlib", "-C", "metadata=live"]
    features = [part for name in sorted(crate.features) for part in ("--cfg", f'feature="{name}"')]
    command = [kit["RUSTC"], "--edition", crate.edition, "--crate-name", crate.name, *kind, *features, "-o", target, "--cap-lints", "allow", "-C", "debuginfo=0", "-C", "codegen-units=16", "--error-format", "short", crate.root, *externs, "-L", "dependency=" + kit["OUT"], *[part for folder in libraries.folders() for part in ("-L", "dependency=" + folder)]]
    version = {"CARGO_PKG_VERSION": "0.0.0", "CARGO_PKG_VERSION_MAJOR": "0", "CARGO_PKG_VERSION_MINOR": "0", "CARGO_PKG_VERSION_PATCH": "0"}
    done = subprocess.run(command, cwd=crate.folder, env={**os.environ, **version, "CARGO_MANIFEST_DIR": crate.folder, "CARGO_PKG_NAME": crate.package, "CARGO_CRATE_NAME": crate.name})
    if done.returncode: sys.exit(done.returncode)
    print("built", crate.package, "(tests)" if test else "", flush=True)
    return target


def library(package):
    """🏗️ The library of an ISO 16757 crate, built once."""
    if package not in built: built[package] = link(crates[package], False)
    return built[package]


tested = crates[f"{kit['PREFIX']}-{NAME}"]
program = link(tested, True)
peak = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss // 1048576
code = subprocess.run([program, "--test-threads=1", *FILTER], cwd=tested.folder).returncode
print(f"peak of rustc {peak} MB")
sys.exit(code)

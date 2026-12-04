"""Compile the native generation tests with one release's dependency artifacts."""
from pathlib import Path, PureWindowsPath, PurePosixPath
import json
import subprocess
import sys

ticket = Path(__file__).resolve().parent
checkout = Path.cwd()
owner = next(checkout.glob("*/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🦀️.rs"))
fixture = owner.parent / "🚪️dispatch/🧪️tests/paths.json"
for row in json.loads(fixture.read_bytes()):
    for name, kind in [("windows", PureWindowsPath), ("unix", PurePosixPath)]:
        assert (kind(row["left"]) == kind(row["right"])) == row[name], row
deps = {}
directories = set()
for line in Path(sys.argv[2]).read_text().splitlines():
    if not line.startswith('{"reason":"compiler-artifact"'):
        continue
    artifact = json.loads(line)
    name = artifact["target"]["name"]
    for filename in artifact["filenames"]:
        path = Path(filename)
        if path.suffix in (".rlib", ".rmeta", ".so", ".dylib", ".dll"):
            directories.add(path.parent)
        if path.suffix == ".rlib" and name in ("serde_json","semio_framework_hash","semio_framework_schema_validator"):
            if name not in deps or artifact["profile"]["opt_level"]=="3":
                deps[name] = path
out = ticket / "🗑️generated"
flags = [sys.argv[1], "--edition=2021", "-Awarnings", "-C", "lto=thin", "-C", "opt-level=3",
         *[w for p in sorted(directories) for w in ("-L", "dependency="+str(p))],
         *[w for n,p in deps.items() for lib in (p, p.with_suffix(".rmeta")) if lib.exists()
           for w in ("--extern", n+"="+str(lib))]]

def mount(path):
    return "#![cfg_attr(windows, feature(windows_by_handle))]\n#[path="+json.dumps(str(path),ensure_ascii=False)+"] mod installation;\n"

if sys.argv[3:4] != ["--benchmark"]:
    source = out / "install-path-tests.rs"
    source.write_text(mount(owner))
    binary = out / "install-path-tests"
    subprocess.run([*flags, "--test", source, "-o", binary],check=True)
    subprocess.run([binary, *sys.argv[3:]],check=True)
else:
    from statistics import median
    snapshot, store = (Path(arg).resolve() for arg in sys.argv[4:])
    binaries = []
    for label, path in [("before", snapshot / owner.relative_to(checkout)), ("after", owner)]:
        source = out / f"installed-record-{label}.rs"
        source.write_text(mount(path) + """
fn main() {
    let path = std::env::args_os().nth(1).unwrap();
    let store = installation::Store::open(std::path::Path::new(&path), installation::Platform::host()).unwrap();
    let started = std::time::Instant::now();
    for _ in 0..250 {
        std::hint::black_box(store.active().unwrap().unwrap());
    }
    println!("{}", started.elapsed().as_nanos()/250);
}
""")
        binary = out / f"installed-record-{label}"
        subprocess.run([*flags, source, "-o", binary],check=True)
        binaries.append(binary)
    values = {p.name:[] for p in binaries}
    for i in range(12):
        for binary in (binaries if i%2 == 0 else reversed(binaries)):
            values[binary.name].append(int(subprocess.check_output([binary,store])))
    print(json.dumps({key:{"medianNs":median(rows), "nsPerSelection":rows} for key,rows in values.items()}))

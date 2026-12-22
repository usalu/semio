from pathlib import Path
import subprocess
import sys

root = Path(__file__).parent / "🗑️generated" / "split-explicit"
root.mkdir(exist_ok=True)
source = root / "p.rs"
source.write_text('#[no_mangle] pub extern "C" fn add(x: u32) -> u32 { x + 1 }\n')
rustc = Path(sys.argv[1])
common = [
    "--crate-name", "probe", "--crate-type", "cdylib", "--target", "wasm32-wasip2",
    "--edition=2021", "-Copt-level=s", "-Clto=thin", "-Ccodegen-units=16",
    "-Cextra-filename=-unit", "-Clink-arg=--threads=1", "-Zno-parallel-backend",
    "--error-format=json", "--json=artifacts",
]

def run(*arguments):
    subprocess.run([rustc, *common, *map(str, arguments)], check=True)

ordinary = root / "ordinary"
split = root / "split"
private = root / "private"
for path in (ordinary, split, private):
    path.mkdir(exist_ok=True)
run(source, "--out-dir", ordinary, "--emit=dep-info,link")
run(source, "--out-dir", private, f"--emit=dep-info={split}/probe-unit.d,link={split}/probe-unit.wasm", "-Zno-link")
print("split outputs", sorted(p.name for p in split.iterdir()), flush=True)
print("private rlink", sorted(p.name for p in private.glob("*.rlink")), flush=True)
rlink = private / "probe-unit.rlink"
run(rlink, "--out-dir", split, "--emit=dep-info,link", "-Zlink-only")
wasm = "probe-unit.wasm"
assert (ordinary / wasm).read_bytes() == (split / wasm).read_bytes()
assert (split / "probe-unit.d").is_file()
print(f"identical cdylib components, {(split / wasm).stat().st_size} bytes", flush=True)

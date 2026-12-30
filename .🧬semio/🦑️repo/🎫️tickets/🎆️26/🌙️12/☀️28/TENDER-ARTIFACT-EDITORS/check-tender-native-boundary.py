"""🧪 Type-check Tender's split against an exact warm framework dependency graph."""
from pathlib import Path
import json
import os
import subprocess
import tomllib

ticket = Path(__file__).resolve().parent
cache = ticket / "🗑️generated/native-types/hub/debug/build"
output = ticket / "🗑️generated/tender-split"
output.mkdir(exist_ok=True)
root = Path.cwd()
artifacts = root / "✏️s/🔌️plugins/📑️tender/🗿️artifacts"
hub = root / "🌎️hub"
workspace = tomllib.loads((hub / "Cargo.toml").read_text())["workspace"]["package"]
packages = {
    "semio_tendering": artifacts / "tendering/📦️packages/🦀️rust/Cargo.toml",
    **{f"semio_tender_{name}": artifacts / name / "📦️packages/🦀️rust/Cargo.toml" for name in ("gaeb", "onorm", "sia")},
    "semio_tender_native": artifacts / "tendering/🧬️native/📦️packages/🦀️rust/Cargo.toml",
    "semio_hub_tender_component": hub / "🧩️compositions/📑️tender/🧩️component/📦️packages/🦀️rust/Cargo.toml",
}

def warm(crate, fingerprint=None, test=False):
    flavor = "test-lib" if test else "lib"
    base = cache / crate
    if not base.is_dir():
        base = cache / crate.replace("_", "-")
    options = []
    for path in base.glob(f"*/fingerprint/{flavor}-{crate}.json"):
        unit = path.parent.parent
        try:
            stamp = bytes.fromhex(path.with_suffix("").read_text().strip())
            data = json.loads(path.read_text())
        except (OSError, ValueError):
            continue
        if len(stamp) != 8 or (fingerprint is not None and int.from_bytes(stamp, "little") != fingerprint):
            continue
        outputs = unit / "out"
        files = [p for p in outputs.glob(f"lib{crate}-{unit.name}.*") if p.suffix in {".rmeta", ".rlib", ".dylib", ".so", ".dll"}]
        if files:
            options.append((path.stat().st_mtime_ns, data, files))
    if not options:
        raise RuntimeError(f"No complete saved fingerprint for {flavor} {crate} ({fingerprint})")
    _, data, files = max(options, key=lambda row: row[0])
    return data, files

def deps(data):
    return {entry[1]: entry[3] for entry in data["deps"]}

def compile(crate, expected, replacements, test=False):
    manifest = packages[crate]
    meta = tomllib.loads(manifest.read_text())
    source = (manifest.parent / meta["lib"]["path"]).resolve()
    edition = meta["package"]["edition"]
    if isinstance(edition, dict):
        edition = workspace["edition"]
    version = meta["package"]["version"]
    if isinstance(version, dict):
        version = workspace["version"]
    native = output / f"lib{crate}{'-tests' if test else ''}.rmeta"
    args = [f"--edition={edition}", "--crate-name", crate, str(source), "--emit=metadata", "-Zthreads=1", "-o", str(native)]
    args += ["--test"] if test else ["--crate-type=rlib"]
    args += [f"-Ldependency={path}" for path in sorted(cache.glob("*/*/out"))]
    args += [f"-Ldependency={output}"]
    for dependency, stamp in expected.items():
        copies = [replacements[dependency]] if dependency in replacements else warm(dependency, stamp)[1]
        args.extend(arg for item in copies for arg in ("--extern", f"{dependency}={item}"))
    flags = output / "rustc-args.txt"
    flags.write_text("\n".join(args) + "\n")
    subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", f"@{flags}"],
                   env={**os.environ, "SEMIO_HOST_CAPACITY": "off", "CARGO_PKG_VERSION": version}, check=True)
    return native

old_hub = deps(warm("semio_hub_tender_component", test=True)[0])
replacements = {}
for crate in ("semio_tendering", "semio_tender_gaeb", "semio_tender_onorm", "semio_tender_sia"):
    rows = (cache / crate.replace("_", "-")).glob(f"*/fingerprint/lib-{crate}.json")
    recipe = max(rows, key=lambda path: path.stat().st_mtime_ns)
    original = deps(json.loads(recipe.read_text()))
    replacements[crate] = compile(crate, original, replacements)

native_manifest = tomllib.loads(packages["semio_tender_native"].read_text())
native_deps = {name.replace("-", "_"): old_hub[name.replace("-", "_")] for name in native_manifest["dependencies"]}
replacements["semio_tender_native"] = compile("semio_tender_native", native_deps, replacements)
compile("semio_tender_native", native_deps, replacements, test=True)
hub_manifest = tomllib.loads(packages["semio_hub_tender_component"].read_text())
hub_deps = {name.replace("-", "_"): old_hub.get(name.replace("-", "_")) for name in {*hub_manifest["dependencies"], *hub_manifest["dev-dependencies"]}}
compile("semio_hub_tender_component", hub_deps, replacements, test=True)
print("Both Tender crates and their test modules type-checked against the saved framework dependencies")

"""📐 Reconstruct locked CLI source envelopes with registered generated products."""
from hashlib import file_digest
import json
import os
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
repo = next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
root, producer_log, output, bun = (Path(arg).resolve() for arg in sys.argv[1:5])
output.mkdir(parents=True, exist_ok=True)
target = sys.argv[5]
options = sys.argv[6:]
library_tests = "--test-lib" in options
product_maps = [path for path in options if path != "--test-lib"]
platform, arch = {
    "aarch64-apple-darwin": ("macos", "aarch64"),
    "aarch64-unknown-linux-musl": ("linux", "aarch64"),
    "x86_64-pc-windows-msvc": ("windows", "x86_64"),
}[target]
tool = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
env = dict(os.environ, CARGO_HOME=str(repo / ".cache/b/r/m/cargo/home"),
    CARGO_TARGET_DIR=str(output / "target"), RUSTC=str(tool / "rustc"),
    RUSTC_WRAPPER="", RUSTC_WORKSPACE_WRAPPER="")

def run(command, **options):
    return subprocess.run(command, cwd=root, env=env, check=True, timeout=180, **options).stdout

def digest(path):
    with path.open("rb") as stream:
        return file_digest(stream, "sha256").hexdigest()

lock = digest(root / "Cargo.lock")
graph_path = output / f"{platform}-graph.json"
selection = ["test", "--lib", "--no-run"] if library_tests else ["build", "--bin", "repo"]
graph_path.write_bytes(run([tool / "cargo", "-Z", "unstable-options", *selection,
    "--unit-graph", "--locked", "--offline", "--release", "--target", target,
    "-p", "semio-framework-repo-cli"], stdout=subprocess.PIPE))
cfg, cache = {}, {}
for index, unit in enumerate(json.loads(graph_path.read_bytes())["units"]):
    if not unit["pkg_id"].startswith("path+file:"):
        continue
    options = ["--edition=" + unit["target"]["edition"]]
    for key in ("opt_level", "panic", "debuginfo", "codegen_units", "debug_assertions", "overflow_checks"):
        value = unit["profile"][key]
        if value is not None:
            options.append(f"-C{key.replace('_', '-')}={str(value).lower()}")
    if "proc-macro" in unit["target"]["kind"]:
        options.append("--crate-type=proc-macro")
    if unit["mode"] == "test":
        options.append("--test")
    key = tuple(options)
    if key not in cache:
        cache[key] = run([tool / "rustc", "--print", "cfg", "--target", target, *options],
            stdout=subprocess.PIPE, text=True).splitlines()
    cfg[index] = cache[key]

cfg_path = output / f"{platform}-cfg.json"
cfg_path.write_text(json.dumps(cfg))
generated = output / f"{platform}-generated.json"
products = {}
for line in producer_log.read_text().splitlines():
    if not line.startswith('{"reason":"build-script-executed"'):
        continue
    record = json.loads(line)
    identity = record["package_id"]
    if identity.startswith("path+file:"):
        products[identity.rsplit("#", 1)[1].split("@", 1)[0]] = record["out_dir"]
for paths in product_maps:
    products.update(json.loads(Path(paths).read_text()))
generated.write_text(json.dumps(products))
env["SEMIO_NATIVE_SOURCE_AUDIT_STRICT"] = "1"
assert digest(root / "Cargo.lock") == lock
with (output / f"{platform}-audit.json").open("wb") as stream:
    audit = subprocess.run([bun, ticket / "audit-native-source-envelope.mjs", graph_path,
        root, platform, arch, "--project-ui", cfg_path, generated], cwd=root,
        env=env, stdout=stream, timeout=180)
assert audit.returncode in (0, 1)
assert digest(root / "Cargo.lock") == lock
rows = json.loads((output / f"{platform}-audit.json").read_bytes())
failures = [row for row in rows if row.get("error") or row["excess"] or row["missingGenerated"]]
cli = next(row for row in rows if row["name"] == "semio_framework_repo_cli")
print(json.dumps({"platform": platform, "lock": lock, "audited": len(rows),
    "observed": cli.get("observed"), "limits": cli.get("limits"),
    "failures": [{key: row.get(key) for key in ("name", "kind", "error", "excess", "missingGenerated")} for row in failures]}))
assert bool(audit.returncode) == bool(failures)
sys.exit(audit.returncode)

from pathlib import Path
import os
import subprocess
import sys

compiler, *arguments = sys.argv[1:]
variants = {
    "optimized-buffered": ("fkb", "buffered"),
    "optimized-maps": ("fkm", "maps"),
    "optimized-parallel": ("fkp", "parallel"),
    "optimized-paired": ("fkq", "paired"),
    "optimized-aligned": ("fka", "aligned"),
    "optimized-adaptive": ("fkt", "adaptive"),
}
variant = arguments[0] if arguments else "debug"
fast = variant in variants
optimized = variant == "optimized" or fast
directory, suffix = variants.get(variant, ("fko", "optimized") if optimized else ("fkc", ""))
ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
deps = generated / ("optimized/release/deps" if optimized else "entry/debug/deps")
contract = generated / directory
contract.mkdir(exist_ok=True)
env = dict(os.environ, OUT_DIR=str(contract))
base = [compiler, "--edition=2021", "-C", "debuginfo=0", "-L", f"dependency={deps}"]
if optimized:
    base.append("-O")

def dependency(name):
    rlib = max(deps.glob(f"lib{name}-*.rlib"), key=lambda file: file.stat().st_mtime)
    return ["--extern", f"{name}={rlib}"]

source = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/📝️worker-report/📦️packages/🦀️rust/build.rs")
subprocess.run([*base, "--crate-name", "fleet_report_contract", *dependency("serde_json"), source, "-o", str(contract / "contract")], check=True)
subprocess.run([str(contract / "contract")], env=env, check=True)
for name in ("semio_framework_hash", "semio_framework_repo_dashboard_fleet", "semio_framework_pack_json", "semio_framework_schema_validator"):
    if name == "semio_framework_pack_json" and fast:
        package = "🧰️framework/🔨️modules/🎒️pack/🔤️json/🦀️.rs"
        rlib = contract / "libsemio_framework_pack_json.rlib"
        externs = []
        for crate in ("value_native_receiving_original", "pack_json_canonical", "pack_json_float", "value", "value_ordered", "value_persistent", "value_native_owned", "value_factory"):
            externs.extend(dependency("semio_framework_" + crate))
        subprocess.run([*base, "--crate-name", name, "--crate-type=rlib", "-C", "metadata=buffered_replay", *externs, package, "-o", str(rlib)], check=True)
        base.extend(["--extern", f"{name}={rlib}"])
        continue
    if name == "semio_framework_schema_validator" and fast:
        validator = "🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🦀️rust/🦀️.rs"
        rlib = contract / "libsemio_framework_schema_validator.rlib"
        subprocess.run([*base, "--crate-name", name, "--crate-type=rlib", *dependency("semio_framework_value"), validator, "-o", str(rlib)], check=True)
        base.extend(["--extern", f"{name}={rlib}"])
        continue
    base.extend(dependency(name))
output = "fleet-key-samples" + ("-" + suffix if suffix else "")
subprocess.run([*base, str(ticket / "verify-fleet-key-samples.rs"), "-o", str(generated / output)], env=env, check=True)

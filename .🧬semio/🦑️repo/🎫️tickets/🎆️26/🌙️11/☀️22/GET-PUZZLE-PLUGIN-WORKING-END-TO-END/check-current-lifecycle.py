"""🔬 Relink the edited Plugin ownership package against the declared-capture Cargo fingerprint."""

from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
import sys
import tomllib

root = Path.cwd()
ticket = Path(__file__).resolve().parent
resolver = ticket / "relink-native-emission-receipt.py"
context = {"__file__": str(resolver)}
exec(compile(resolver.read_text().split("\nsources = [", 1)[0], str(resolver), "exec"), context)
record, = (r for r in context["cone"] if context["library"](r).name.startswith("libsemio_plugin_ownership-"))
package = tomllib.loads((root / "Cargo.toml").read_text())["workspace"]["dependencies"]["semio-plugin-ownership"]
owner = root / package["path"]
manifest = tomllib.loads((owner / "Cargo.toml").read_text())
source = (owner / manifest["lib"]["path"]).resolve()
watch = source.parents[1] / "⚠️failure/🦀️.rs"
initial = sha256(watch.read_bytes()).hexdigest()
output = context["generated"] / "lifecycle-check"
output.mkdir(exist_ok=True)
env = {**os.environ, "CARGO_MANIFEST_DIR": str(owner), "CARGO_PKG_VERSION": manifest["package"]["version"],
       "CARGO_PKG_NAME": "semio-plugin-ownership", "RUST_MIN_STACK": "134217728",
       "PUZZLE_EMISSION_LAW": str(context["plugin"] / "👷️job/📨️emission/🎟️capture/🧪️tests/🔣️.json")}
dependencies = {name: context["library"](context["index"][digest])
                for _, name, _, digest in context["metadata"](record)["deps"]}
assert "testkit" in json.loads(context["metadata"](next(
    context["index"][digest] for _, name, _, digest in context["metadata"](record)["deps"]
    if name == "semio_framework_job"))["features"])


def compile_crate(crate, source, artifacts, flags):
    args = [str(source), "--crate-name", crate, "--edition", "2021", "-C", "debuginfo=0", "-Z", "threads=1",
            "--cap-lints=allow", "--error-format=short", *flags]
    for name, file in artifacts.items():
        if file.with_suffix(".rmeta").is_file():
            args += ["--extern", f"{name}={file.with_suffix('.rmeta')}"]
        args += ["--extern", f"{name}={file}"]
    for directory in sorted({context["library"](r).parent for r in context["closure"](record)} | {output}):
        args += ["-L", f"dependency={directory}"]
    response = output / f"{crate}.args"
    response.write_text("\n".join(args) + "\n")
    subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", f"@{response}"], cwd=owner, env=env, check=True)


old = sys.argv[1:] == ["--retained"]
library = context["library"](record) if old else output / "libsemio_plugin_ownership_physical.rlib"
if not old:
    compile_crate("semio_plugin_ownership", source, dependencies,
                  ["--crate-type=rlib", "-C", "metadata=puzzle_lifecycle_physical", "-o", str(library)])
exe = output / ("physical-lifecycle.exe" if os.name == "nt" else "physical-lifecycle")
flags = ["--test", "-o", str(exe)]
if sys.platform == "linux":
    flags += ["-C", "link-arg=-Wl,--strip-debug"]
compile_crate("physical_lifecycle", ticket / "verify-physical-lifecycle.rs",
              {**dependencies, "semio_plugin_ownership": library}, flags)
assert initial == sha256(watch.read_bytes()).hexdigest(), "Lifecycle helper changed during compilation"
print("Ownership source SHA-256", initial, "retained dependency" if old else "compiled current source", flush=True)
raise SystemExit(subprocess.run([exe, "--exact", "lifecycle_release_keeps_its_physical_receipt"], env=env, cwd=owner).returncode)

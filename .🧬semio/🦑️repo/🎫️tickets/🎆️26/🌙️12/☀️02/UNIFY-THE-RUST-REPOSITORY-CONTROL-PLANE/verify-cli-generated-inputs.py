"""🏭️ Compile the maintained CLI build script and materialize its exact inputs without linking Repo."""
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
import sys

repo, rustc, debug, destination = (Path(arg).resolve(strict=True) for arg in sys.argv[1:])
cli = repo / "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli"
package = cli / "📦️packages/🦀️rust"
fingerprints = debug / ".fingerprint"
record = max(fingerprints.glob("semio-framework-repo-cli-*/build-script-build-script-build.json"),
             key=lambda path: path.stat().st_mtime_ns)
dependencies = debug / "deps"
generated = destination / "out"
generated.mkdir(exist_ok=True)
release = "semio_framework_repo_cli_help_catalogue"
arguments = [rustc, "--edition=2021", "-L", f"dependency={dependencies}"]


def dependency(name, digest):
    for marker in fingerprints.glob("*/lib-" + name):
        if int.from_bytes(bytes.fromhex(marker.read_text()), "little") == digest:
            library = dependencies / f"lib{name}-{marker.parent.name.rsplit('-', 1)[1]}.rlib"
            if library.is_file():
                return f"{name}={library}"
    raise ValueError(f"No retained crate matches the Cargo build script input {name}")


resolved = {name: dependency(name, digest) for _, name, _, digest in json.loads(record.read_text())["deps"]
            if name in {"serde", "serde_json", "semio_framework_schema_validator"}}
assert set(resolved) == {"serde", "serde_json", "semio_framework_schema_validator"}
help_library = destination / f"lib{release}.rlib"
help_source = cli / "🧭️repo-cli/📖️help/🏭️catalogue/🦀️.rs"
subprocess.run([*arguments, "--crate-name", release, "--crate-type=rlib", "--extern", resolved["serde_json"],
                help_source, "-o", help_library], check=True)
resolved[release] = f"{release}={help_library}"
driver = destination / ("generator.exe" if os.name == "nt" else "generator")
compile_arguments = [value for definition in resolved.values() for value in ("--extern", definition)]
subprocess.run([*arguments, *compile_arguments, package / "build.rs", "-o", driver], check=True)
subprocess.run([driver], cwd=package, env={**os.environ, "CARGO_MANIFEST_DIR": str(package), "OUT_DIR": str(generated)}, check=True)
entries = {file.name: sha256(file.read_bytes()).hexdigest() for file in sorted(generated.iterdir())}
print(json.dumps(entries, indent=2))

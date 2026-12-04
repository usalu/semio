"""Compile and run the sealed help owner from a standalone directory."""
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
import sys

compiler, = sys.argv[1:]
ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
reference = generated / "help-compiled"
integrated = generated / "help-custody"
destination = generated / "help-custody-audit"
destination.mkdir(exist_ok=True)
help_names = ("build-help.rs", "build-help-index.json")
before = {name: sha256((reference / name).read_bytes()).hexdigest() for name in help_names}
cli = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli").resolve()
catalogue = cli / "🧭️repo-cli/📖️help/🏭️catalogue/🦀️.rs"
deps = generated / "optimized/release/deps"
arguments = [compiler, "--edition=2021", "-C", "opt-level=3", "-L", f"dependency={deps}"]

def dependency(name):
    rlib = max(deps.glob(f"lib{name}-*.rlib"), key=lambda file: file.stat().st_mtime)
    return ["--extern", f"{name}={rlib}"]

rust_name = "semio_framework_repo_cli_help_catalogue"
library = destination / f"lib{rust_name}.rlib"
subprocess.run([*arguments, "--crate-name", rust_name, "--crate-type=rlib", *dependency("serde_json"), catalogue, "-o", library], check=True)

env = dict(os.environ, OUT_DIR=str(destination))
driver = destination / "driver.rs"
driver.write_text("fn main() { semio_framework_repo_cli_help_catalogue::write(std::path::Path::new(\".\")); }\n")
binary = destination / "generate"
subprocess.run([*arguments, "--crate-name", "help_catalogue_driver", "--extern", f"{rust_name}={library}", driver,
                "-o",binary], cwd=destination, env=env, check=True)
subprocess.run([binary], cwd=destination, env=env, check=True)
after = {name: sha256((destination / name).read_bytes()).hexdigest() for name in help_names}
assert before == after, (before, after)
assert {name: sha256((integrated / name).read_bytes()).hexdigest() for name in help_names} == after
print(json.dumps(after))

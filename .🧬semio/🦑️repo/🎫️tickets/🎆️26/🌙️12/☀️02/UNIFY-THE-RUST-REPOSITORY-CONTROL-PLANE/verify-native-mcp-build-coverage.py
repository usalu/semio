"""🏗️ Run the sealed production policy compiler against corrected and historical documents."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile
import tomllib

parser = argparse.ArgumentParser()
parser.add_argument("fixed", type=Path)
parser.add_argument("broken", type=Path)
parser.add_argument("deps", type=Path)
args = parser.parse_args()
ticket = Path(__file__).resolve().parent
fixed = args.fixed.resolve(strict=True)
deps = args.deps.resolve(strict=True)
channel = tomllib.loads((fixed/"rust-toolchain.toml").read_text())["toolchain"]["channel"]
rustc = subprocess.check_output(["rustup", "which", "--toolchain", channel, "rustc"], text=True).strip()
module = next(fixed.glob("🧰*/🛍*/🦑*/🔨*/🔌*mcp"))
build = next(module.glob("📦*/🦀*rust/build.rs"))
source = build.read_text()
command = [rustc, "--edition=2021", "-Cdebuginfo=0", "-L", "dependency=" + str(deps)]
for library in ("serde_json", "regex_automata"):
    archive = max(deps.glob("lib" + library + "-*.rlib"), key=lambda p:p.stat().st_mtime_ns)
    command += ["--extern", library + "=" + str(archive)]
for document_root, expected in ((fixed, 0), (args.broken.resolve(strict=True), 1)):
    relative = module.relative_to(fixed)
    policy = document_root/relative/"🖼️assets/🏗️build-surface.json"
    catalogue = next((document_root/relative.parent).glob("📚*/🏗*build/⚙*operations/🔣*.json"))
    def literal(path):
        return json.dumps(str(path), ensure_ascii=False)
    injected = source
    for name in ("🦀️.rs", "documents.rs"):
        relative_path = "../../🏗️build-surface/📋️coverage/" + name
        assert injected.count(relative_path) == 1
        injected = injected.replace(literal(relative_path), literal((build.parent/relative_path).resolve(strict=True)))
    original = "use semio_framework_repo_build_catalogue::JSON as CATALOGUE;"
    assert injected.count(original) == 1
    injected = injected.replace(original, "const CATALOGUE: &str = include_str!(" + literal(catalogue) + ");")
    original = literal("../../🖼️assets/🏗️build-surface.json")
    assert injected.count(original) == 1
    injected = injected.replace(original, literal(policy))
    with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as directory:
        binary = Path(directory)/("build.exe" if os.name == "nt" else "build")
        subprocess.run([*command, "--crate-name", "policy_check", "-", "-o", binary],
                       check=True, input=injected, text=True)
        result = subprocess.run([binary], env=dict(os.environ, OUT_DIR=directory), capture_output=True, text=True)
        if expected:
            assert result.returncode and "stage lock, stage cargo" in result.stderr, result.stderr
        else:
            assert result.returncode == 0 and (Path(directory)/"build-patterns.rs").stat().st_size, result.stderr
        print(document_root.name, result.returncode, "failed on stage lock and stage cargo" if expected else "generated argument tables")

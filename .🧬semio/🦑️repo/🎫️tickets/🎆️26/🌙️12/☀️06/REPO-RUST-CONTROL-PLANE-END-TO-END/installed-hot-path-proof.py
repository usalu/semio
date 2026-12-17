"""Compile the live installation and compiler ingress tests against their retained Rust identities."""
from pathlib import Path
import os
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
script = ticket / "dispatcher-link-proof.py"
lane, ingress, compiler, sdk = map(Path, sys.argv[1:5])
os.environ["SDKROOT"] = str(sdk.resolve(strict=True))
linker = compiler.resolve(strict=True).parent.parent / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
assert linker.is_file()
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
setup, separator, _ = script.read_text().partition("\ninstalled = rustc(")
assert separator
with tempfile.TemporaryDirectory(prefix="bo-", dir=generated) as work:
    sys.argv = [str(script), str(lane), str(Path(work) / "x")]
    proof = {}
    exec(compile(setup, str(script), "exec"), proof)
    def run_compiler(arguments, **options):
        assert arguments[:6] == ["repo", "tools", "exec", "--light", "rustc", "--"]
        return subprocess.run([compiler.resolve(strict=True), *arguments[6:]], **options)
    proof["run"] = run_compiler
    out = proof["out"]
    flags = ["--test", "-Zunstable-options", "-Clinker-flavor=darwin-lld", f"-Clinker={linker}"]
    core = proof["rustc"]("semio_framework_repo_installation", proof["installer"], out / "boot-tests",
                          [*flags, *proof["installer_flags"]])
    artifacts = dict(os.environ, SEMIO_TEST_ARTIFACT_DIR=str(generated))
    subprocess.run([core, "dispatch::command::tests"], check=True, env=artifacts, timeout=60)
    gate = proof["rustc"]("repo_compiler_ingress", ingress, out / "ingress-tests",
                          [*flags, *proof["split"]("serde_json", proof["json"])])
    subprocess.run([gate], check=True, timeout=30)

"""🪪️ Compile and run the process session owner and its independent companion corpus."""
from pathlib import Path
import subprocess

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
source = Path("🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions")
deps = generated / "entry/debug/deps"
output = generated / "cli-test-strict-envelope/pinned-laws"
output.mkdir(exist_ok=True)
compiler = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
fingerprints = {
    "semio_framework_native_storage_contract": "553883a9579071bc",
    "semio_framework_process_identity": "f8572a9f123a958b",
    "semio_framework_hash": "1c4d37780d918e62",
    "serde_json": "4d63304f9b4a25f1",
}

def compile_source(name, unit, kind, externs, target):
    args = [compiler, f"--crate-name={name}", "--edition=2021", "-Cdebuginfo=0", kind,
            "-L", f"dependency={deps}", "-L", f"dependency={output}"]
    for library, artifact in externs.items():
        assert artifact.is_file(), artifact
        args.extend(["--extern", f"{library}={artifact}"])
    subprocess.run([*args, unit, "-o", target], check=True)

externs = {name: deps / f"lib{name}-{fingerprint}.rlib" for name, fingerprint in fingerprints.items()}
owner = output / "libsemio_framework_agent_sessions.rlib"
compile_source("semio_framework_agent_sessions", source / "🦀️.rs", "--crate-type=rlib", externs, owner)
owner_test = output / "agent-sessions-owner-law"
compile_source("semio_framework_agent_sessions", source / "🦀️.rs", "--test", externs, owner_test)
subprocess.run([owner_test, "--test-threads=1"], check=True)
companion = output / "agent-sessions-companion-laws"
compile_source("semio_framework_agent_sessions_tests", source / "🧪️tests/🧿️companion/🦀️.rs",
    "--test", {"serde_json": externs["serde_json"], "semio_framework_agent_sessions": owner}, companion)
subprocess.run([companion, "--test-threads=1"], check=True)

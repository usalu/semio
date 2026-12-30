"""🧪 Compile the live return-budget crate and its actual scope-quote tests against pinned cached dependencies."""
import json
import os
from pathlib import Path
import subprocess
import tempfile

root = Path.cwd()
ticket = Path(__file__).parent
build = Path(os.environ.get("SEMIO_PORTABLE_RUST_BUILD", "/private/tmp/claude-501/s/068211072079/scratchpad/block-build-lane/b/debug/build"))
base = root / "🧰️framework/🔨️modules/🧵️job/📬️outcome/🪙️budget"
package = build / "semio-framework-job-return-budget"
lane = os.environ.get("SEMIO_RETURN_BUDGET_FINGERPRINT", "800b5532c84cb366")
fingerprint = package / lane / "fingerprint/lib-semio_framework_job_return_budget.json"
if not fingerprint.is_file():
    raise SystemExit(f"Missing pinned return-budget fingerprint: {fingerprint}")
identities = {row[1]: row[3] for row in json.loads(fingerprint.read_text())["deps"]}
editor = build / "semio-s-artifact-block-3d-editor/02a8f9b84b76be8b/fingerprint/test-lib-semio_s_artifact_block_3d_editor.json"
identities.update({row[1]: row[3] for row in json.loads(editor.read_text())["deps"] if row[1] == "serde_json"})
print("fingerprint", fingerprint, flush=True)

def library(alias):
    expected = identities[alias]
    matches = []
    for artifact in build.glob("*/*/out/lib" + alias + "-*.rlib"):
        metadata = artifact.with_suffix(".rmeta")
        if not metadata.is_file():
            continue
        for stamp in (artifact.parent.parent / "fingerprint").glob("lib-*"):
            if stamp.suffix == "" and len(stamp.read_text()) == 16 and int.from_bytes(bytes.fromhex(stamp.read_text()), "little") == expected:
                matches.append(artifact)
                break
    if len(matches) != 1:
        raise RuntimeError(f"Expected one pinned {alias} artifact, found {matches}")
    return matches[0]

def extern(alias, artifact):
    return ["--extern", f"{alias}={artifact}", "--extern", f"{alias}={artifact.with_suffix('.rmeta')}"]

generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as temp:
    out = Path(temp)
    deps = out / "deps"
    deps.mkdir()
    for artifact in build.glob("*/*/out/*"):
        if artifact.suffix in {".rlib", ".rmeta", ".dylib", ".so", ".dll", ".a"}:
            link = deps / artifact.name
            if not link.exists():
                link.symlink_to(artifact)
    aliases = ["semio_framework_job_payload", "semio_framework_value_native_receiving_frame", "semio_framework_value_retained_clone", "semio_framework_value_control_contract", "semio_framework_value_native_outcome", "semio_framework_job_return_escrow_publication", "semio_framework_trace"]
    flags = ["-L", f"dependency={deps}"]
    for alias in aliases:
        flags += extern(alias, library(alias))
    compiled = out / "libsemio_framework_job_return_budget.rlib"
    subprocess.run(["rustc", "--edition=2021", "--crate-name", "semio_framework_job_return_budget", "--crate-type=rlib", str(base / "🦀️.rs"), *flags, "-o", str(compiled)], check=True)
    tests = out / "scope-quote-tests"
    args = ["rustc", "--edition=2021", "--test", "--crate-name", "scope_quote_tests", str(base / "🧪️tests/🎟️scope-quote/🦀️.rs"), "-L", f"dependency={deps}", "--extern", f"semio_framework_job_return_budget={compiled}"]
    for alias in ["semio_framework_value_control_contract", "serde_json"]:
        args += extern(alias, library(alias))
    subprocess.run([*args, "-o", str(tests)], check=True)
    subprocess.run([str(tests), *os.sys.argv[1:]], check=True)

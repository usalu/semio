"""🧹 Exercise exact run-record recovery against one bounded disposable ledger."""
from pathlib import Path
import hashlib
import json
import os
import subprocess
import sys
import tempfile

archives = Path(sys.argv[1]).resolve(strict=True)
compiler = Path(sys.argv[2]).resolve(strict=True)
sdk = Path(sys.argv[3]).resolve(strict=True)
ticket = Path(__file__).resolve().parent
owner = Path("🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record").resolve(strict=True)
source = (owner / "🦀️.rs").read_text()
schema = owner / "🧬️schema/🔣️.json"
capture = (owner / "🎚️capture/🦀️.rs").read_text()
law = owner / "🧪️tests/reap-concurrency.rs"
outputs = [path for path in sorted(archives.glob("*/*/out")) if path.is_dir()]
libraries = {p.name: p for output in outputs for p in output.iterdir() if p.suffix == ".rlib"}
identities = {
    "serde_json": ("serde_json", "456b6909a53a04c5"),
    "process_identity": ("semio_framework_process_identity", "05a947291bebbb36"),
    "semio_framework_agent_sessions": ("semio_framework_agent_sessions", "b96bb5b6de9959c6"),
    "semio_framework_runtime_language": ("semio_framework_runtime_language", "09979e23d6abb77a"),
}
physical = "semio_framework_physical_lock"
if "PhysicalLock" in source:
    identities[physical] = (physical, "662f2ff1e07e5b2b")

def between(text, begin, end):
    assert text.count(begin) == 1, begin
    start = text.index(begin)
    return text[start:text.index(end, start + len(begin))]

def line(prefix):
    return next(row for row in source.splitlines() if row.startswith(prefix))

rust = r"""
use serde_json::{json,Value};
use semio_framework_agent_sessions::{atomic,now,number,rows,text};
use semio_framework_runtime_language as language_text;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
"""
if physical in identities:
    rust += "use semio_framework_physical_lock::PhysicalLock;\n"
rust += line("static SCHEMA:").replace('"🧬️schema/🔣️.json"', json.dumps(str(schema), ensure_ascii=False)) + "\n"
rust += line("fn policy()") + "\n"
rust += between(source, "#[cfg(not(windows))]\nfn private_file_mode", "pub struct Run {")
rust += "mod capture {\n" + between(capture, "use serde_json::", "pub(super) fn relay(") + "}\n"
rust += between(source, "fn failure()", '#[cfg(test)]\n#[path = "🧪️tests/reap-concurrency.rs"]')
rust += f'#[path="{law}"] mod reap_tests;\n'
with tempfile.TemporaryDirectory(prefix="r", dir=ticket / "🗑️generated") as work:
    scratch = Path(work).resolve()
    exe = scratch / "reap-law"
    argument_file = scratch / "args"
    wrapper = scratch / "reap-law.rs"
    wrapper.write_text(rust)
    env = {**os.environ, "SDKROOT": str(sdk), "SEMIO_TEST_ARTIFACT_DIR": str(scratch),
           "TMPDIR": str(scratch), "TMP": str(scratch), "TEMP": str(scratch)}
    syslib = Path(subprocess.check_output([compiler, "--print", "target-libdir"], text=True).strip())
    arguments = ["--test", "--crate-name", "run_reap_law", "--edition=2021", "-Adead_code", "-Aunused_imports",
                 str(wrapper), "-o", str(exe), "-Zunstable-options", "-Clinker-flavor=darwin-lld",
                 "-Clinker=" + str(syslib.parent / "bin/rust-lld")]
    for alias, (package, fingerprint) in identities.items():
        library = libraries[f"lib{package}-{fingerprint}.rlib"]
        assert library.with_suffix(".rmeta.semio-deps").is_file()
        for ext in (".rlib", ".rmeta"):
            arguments.append(f"--extern={alias}={library.with_suffix(ext)}")
    arguments.extend(f"-Ldependency={path}" for path in outputs)
    argument_file.write_text("\n".join(arguments) + "\n")
    print(json.dumps({"runRecordSourceSha256": hashlib.sha256(source.encode()).hexdigest(), "archives": str(archives)}), flush=True)
    subprocess.run([compiler, "@" + str(argument_file)], env=env, check=True)
    subprocess.run([exe, "--nocapture", "--test-threads=1"], env=env, check=True)

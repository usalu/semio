"""🐧 Build the repository store probe test against its Linux kernel target."""
from pathlib import Path
import hashlib
import json
import subprocess
import sys

ticket = Path(__file__).resolve().parent
root = next(p for p in ticket.parents if (p / "MODULE.bazel").is_file())
generated = ticket / "🗑️generated"
source = root / "🧰️framework/🔨️modules/📁️filesystem/🔌️store-gate/🦀️.rs"
scratch = generated / "linux-store-gate"
scratch.mkdir(exist_ok=True)
unit = scratch / "harness.rs"
unit.write_text("#[path = " + json.dumps(str(source), ensure_ascii=False) + "] mod gate;\n" + """
#[test]
fn already_cancelled_store_read_does_not_start_io() {
    let (writer, reader) = std::sync::mpsc::channel();
    assert!(gate::read_observed(Some(&|| true), move || writer.send(())).is_none());
    assert_eq!(reader.recv_timeout(std::time::Duration::from_secs(2)), Err(std::sync::mpsc::RecvTimeoutError::Disconnected));
}

#[test]
fn kernel_directory_probe() {
    let area = std::path::PathBuf::from(std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").unwrap());
    assert_eq!(gate::probe(&area), "ok");
    let file = area.join("leaf");
    assert_eq!(gate::probe(&file), "missing");
    std::fs::write(&file, b"probe").unwrap();
    assert_eq!(gate::probe(&file), "missing");
    assert_eq!(gate::probe(&area), "ok");
}
""")
compiler = Path(sys.argv[1]).absolute()
deps = generated / "linux-guest/build/aarch64-unknown-linux-musl/debug/deps"
serde = max(deps.glob("libserde_json-*.rlib"), key=lambda p:p.stat().st_mtime)
linker = next(compiler.parents[1].glob("lib/rustlib/*/bin/rust-lld"))
output = scratch / "store-gate-tests"
subprocess.run([compiler, "--test", "--edition=2021", "--target", "aarch64-unknown-linux-musl",
                "-C", f"linker={linker}", "-C", "link-self-contained=yes", "-C", "debuginfo=0",
                "-L", f"dependency={deps}", "--extern", f"serde_json={serde}", unit, "-o", output], check=True)
print(hashlib.sha256(output.read_bytes()).hexdigest(), output, flush=True)

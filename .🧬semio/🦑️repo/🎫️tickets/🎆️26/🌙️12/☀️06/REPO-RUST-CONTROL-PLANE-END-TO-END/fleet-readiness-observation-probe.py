"""Compile the native blocker implementation and check the rendered observation contract."""

import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

owner, formatter, regex_source, bun = (Path(arg).resolve(strict=True) for arg in sys.argv[1:])
ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
archives = generated / "ia-U7YPEZ/files"
toolchain = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
rustc = toolchain / "bin/rustc"
linker = toolchain / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
command = [
    str(rustc), "--edition=2021", "-Zunstable-options", "-Clinker-flavor=darwin-lld",
    f"-Clinker={linker}", "-L", f"dependency={archives}",
]
for crate in ("serde", "serde_json"):
    for kind in ("rmeta", "rlib"):
        [artifact] = archives.glob(f"lib{crate}-*.{kind}")
        command.append(f"--extern={crate}={artifact}")

with tempfile.TemporaryDirectory(prefix="fleet-fresh-", dir=generated) as directory:
    work = Path(directory).resolve()
    env = dict(os.environ, SDKROOT="/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk", TMPDIR=str(work))
    regex = work / "libsemio_framework_repo_js_regex.rlib"
    subprocess.run([rustc, "--edition=2021", "--crate-type=rlib", "--crate-name=semio_framework_repo_js_regex",
                    regex_source, "-o", regex], env=env, check=True, timeout=30)
    native_formatter = re.search(r"^pub fn format_template\(.*?^\}", formatter.read_text(), re.M | re.S)[0]
    source = work / "probe.rs"
    source.write_text(
        'mod readers { pub mod native {\n' + native_formatter + '\n} }\n'
        + f'#[path={json.dumps(str(owner / "🦀️.rs"), ensure_ascii=False)}] mod readiness;\n'
        + '''
fn main() {
    let store = std::env::args_os().nth(1).unwrap();
    let now = std::env::args().nth(2).unwrap().parse().unwrap();
    let workers = readiness::read(std::path::Path::new(&store), Some("m20"), || now).unwrap();
    std::process::exit(readiness::emit(&workers, None, Some("m20"), None, true));
}
'''
    )
    command.extend([f"--extern=semio_framework_repo_js_regex={regex}", str(source)])
    checks = work / "checks"
    subprocess.run([*command, "--test", "-o", checks], env=env, check=True, timeout=30)
    subprocess.run([checks, "--test-threads=1"], env=env, check=True, timeout=20)
    probe = work / "probe"
    subprocess.run([*command, "-o", probe], env=env, check=True, timeout=30)

    directory = work / "store/v1/origins/g1-m20"
    directory.mkdir(parents=True)
    (directory / "fleet-auth.json").write_text("{}")
    heartbeat = directory / "head.json"
    heartbeat.write_text("{}")
    (directory / "ready.json").write_text('{"ready":true,"updatedMs":400000}')
    for now, expected_exit, expected_kind in ((999999, 0, "ready"), (1000000, 1, "unverified-record")):
        os.utime(heartbeat, ns=(now * 1000000, now * 1000000))
        result = subprocess.run([probe, work / "store", str(now)], env=env, text=True, capture_output=True, timeout=10)
        assert result.returncode == expected_exit, result.stderr
        [worker] = json.loads(result.stdout)["workers"]
        assert worker["kind"] == expected_kind, worker
        assert worker["observation"]["heartbeatUpdatedMs"] == now, worker
    print("Native emitted readiness JSON and exit status passed on both sides of the age boundary", flush=True)

    suite = Path(".") / (owner / "🧪️tests/🟦️.ts").relative_to(Path.cwd())
    subprocess.run([bun, "test", "./" + str(suite)], env=env, check=True, timeout=30)
    subprocess.run(["git", "diff", "--check", "--", str(owner)], env=env, check=True, timeout=10)

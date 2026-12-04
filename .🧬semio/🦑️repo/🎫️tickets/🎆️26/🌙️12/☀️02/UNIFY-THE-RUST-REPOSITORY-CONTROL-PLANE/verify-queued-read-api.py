"""🧷 Verify the positive public API and the compiler-enforced lifetime of a queued read."""
from pathlib import Path
import subprocess

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
deps = generated / "entry/debug/deps"
library = max(deps.glob("libsemio_framework_process_lease_transaction-*.rlib"), key=lambda file: file.stat().st_mtime)
rustc = next((Path.home() / ".rustup/toolchains").glob("nightly-2026-07-20-*/bin/rustc"))
for file, expected in [("check-borrowed-lease.rs", None), ("check-borrowed-lease-lifetime.rs", "error[E0505]")]:
    args = [rustc, "--edition=2021", "--crate-type=lib", "--emit=metadata", "--extern",
            f"semio_framework_process_lease_transaction={library}", "-L", f"dependency={deps}",
            "-o", generated / "grant.rmeta", ticket / file]
    result = subprocess.run(args, capture_output=True, text=True)
    if expected is None:
        assert result.returncode == 0, result.stderr
    else:
        assert result.returncode and expected in result.stderr, result.stderr
    print(file, expected or "compiled")

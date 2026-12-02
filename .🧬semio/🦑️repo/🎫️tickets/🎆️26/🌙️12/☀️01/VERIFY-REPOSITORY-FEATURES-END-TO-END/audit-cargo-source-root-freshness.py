"""🔬 Compare Cargo checksum freshness with shared and source-root-specific build directories."""

import json
from pathlib import Path
import subprocess
import tempfile

generated = Path(__file__).resolve().parent / "🗑️generated"
cargo = ["rustup", "run", "nightly-2026-07-20", "cargo"]


def workspace(root, updated):
    """📦 Create identical package identities with an API addition in one snapshot."""
    for path in ("app/src", "codec/src"):
        (root / path).mkdir(parents=True)
    (root / "Cargo.toml").write_text('[workspace]\nresolver = "2"\nmembers = ["app", "codec"]\n')
    (root / "app/Cargo.toml").write_text(
        '[package]\nname = "lane-audit-app"\nversion = "0.1.0"\nedition = "2021"\n'
        '[dependencies]\nlane-audit-codec = { path = "../codec" }\n'
    )
    (root / "codec/Cargo.toml").write_text(
        '[package]\nname = "lane-audit-codec"\nversion = "0.1.0"\nedition = "2021"\n'
    )
    (root / "codec/src/lib.rs").write_text(
        "pub struct Encoder;\n"
        + ("impl Encoder { pub fn next_work_demand(&self) -> u64 { 1 } }\n" if updated else "")
    )
    (root / "app/src/lib.rs").write_text(
        "pub fn demand() -> u64 { lane_audit_codec::Encoder.next_work_demand() }\n"
        if updated else "pub fn demand() -> u64 { 0 }\n"
    )


def check(root, target, label):
    """🧾 Capture Cargo's compilation verdict and dependency freshness observation."""
    result = subprocess.run(
        [*cargo, "-Zchecksum-freshness", "check", "--offline", "--message-format=json",
         "--manifest-path", str(root / "Cargo.toml"), "--target-dir", str(target)],
        cwd=root, capture_output=True, text=True, timeout=30,
    )
    (generated / f"lane-freshness-{label}.log").write_text(result.stdout + result.stderr)
    rows = [json.loads(line) for line in result.stdout.splitlines() if line.startswith("{")]
    dependency = next((row["fresh"] for row in rows
                       if row.get("reason") == "compiler-artifact" and row["target"]["name"] == "lane_audit_codec"), None)
    return result.returncode, dependency


with tempfile.TemporaryDirectory(prefix="l-", dir=generated) as directory:
    parent = Path(directory)
    old, new = parent / "a", parent / "b"
    workspace(old, updated=False)
    workspace(new, updated=True)
    baseline = check(old, parent / "shared", "baseline")
    shared = check(new, parent / "shared", "shared")
    separated = check(new, parent / "separate", "separate")
    assert baseline == (0, False), baseline
    assert separated == (0, False), separated
    print({"baseline": baseline, "shared_after_source_root_change": shared, "separated": separated})

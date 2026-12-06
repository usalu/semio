"""📨 Verify neutral control-frame bytes and measure direct encoding on the retained workload."""
import argparse
import hashlib
import json
from pathlib import Path
import struct
import subprocess
import sys
import tempfile
import tomllib

ticket = Path(__file__).resolve().parent
root = next(parent for parent in ticket.parents if (parent / "Cargo.toml").is_file())
generated = ticket / "🗑️generated"
fixture = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧫️fixtures/🌀️control-plane/control-frames.json"
cases = json.loads(fixture.read_bytes())
for case in cases["cases"]:
    payload = json.dumps(case["value"], ensure_ascii=False, separators=(",", ":")).encode()
    assert payload == case["payload"].encode()
    assert (struct.pack("<IB", len(payload) + 1, 1) + payload).hex() == case["frameHex"]
print(f"{len(cases['cases'])} Python framing vectors passed.", flush=True)

cli = argparse.ArgumentParser(description=__doc__)
cli.add_argument("--benchmark", action="store_true")
cli.add_argument("--output", type=Path)
args = cli.parse_args()
if args.benchmark:
    deps = generated / "entry/debug/deps"
    latest = lambda crate: max(deps.glob(f"lib{crate}-*.rlib"), key=lambda file: file.stat().st_mtime)
    wire = latest("semio_framework_repo_dashboard_wire")
    wire_sha = hashlib.sha256(wire.read_bytes()).hexdigest()
    wire_id = wire.stem.rsplit("-", 1)[1]
    fingerprints = deps.parent / ".fingerprint"
    wire_manifest = fingerprints / f"semio-framework-repo-dashboard-wire-{wire_id}" / "lib-semio_framework_repo_dashboard_wire.json"
    wire_dependencies = json.loads(wire_manifest.read_bytes())["deps"]
    serde_fingerprint = next(row[3] for row in wire_dependencies if row[1] == "serde_json").to_bytes(8, "little").hex()
    serde_entry, = (path for path in fingerprints.glob("serde_json-*/lib-serde_json")
                    if path.read_text().strip() == serde_fingerprint)
    serde_json = deps / ("lib" + serde_entry.parent.name + ".rlib")
    if sys.platform == "darwin":
        symbols = subprocess.check_output(["nm", "-m", str(wire)], text=True, stderr=subprocess.DEVNULL)
        assert "frame_body_length" in symbols, wire
    toolchain = tomllib.loads((root / "rust-toolchain.toml").read_text())["toolchain"]["channel"]
    compiler = subprocess.check_output(["rustup", "which", "--toolchain", toolchain, "rustc"], text=True).strip()
    with tempfile.TemporaryDirectory(prefix="wf-", dir=generated) as scratch:
        path = Path(scratch)
        binary = path / ("benchmark.exe" if sys.platform == "win32" else "benchmark")
        command = [compiler, "--edition=2024", "-L", f"dependency={deps}",
                   "--extern", f"semio_framework_repo_dashboard_wire={wire}",
                   "--extern", f"serde_json={serde_json}",
                   str(ticket / "bench-dashboard-control.rs"), "-o", str(binary)]
        subprocess.run(command, check=True, timeout=30)
        at = 1800000000000
        series = [[at - 300000 + index * 18750, 18750, index, index + 32, index + 15, index + 20] for index in range(16)]
        rows = [{"origin": f"worker-{index:03}", "freshness": "stale", "cpu": .65, "memory": .72, "disk": .42,
                 "unitsPerMinute": 22, "cpuSeries": series, "unitsSeries": series} for index in range(384)]
        payload = path / "fleet.json"
        payload.write_text(json.dumps({"type": "fleet", "snapshot": {"atMs": at, "range": "5m", "rows": rows,
                           "columns": 16, "store": "saved-refreshing"}}, separators=(",", ":")))
        result = json.loads(subprocess.check_output([binary, payload], text=True, timeout=30))
        assert wire_sha == hashlib.sha256(wire.read_bytes()).hexdigest()
        result["wireLibrarySha256"] = wire_sha
        print(json.dumps(result), flush=True)
        if args.output is not None:
            args.output.write_text(json.dumps(result, indent=2) + "\n")

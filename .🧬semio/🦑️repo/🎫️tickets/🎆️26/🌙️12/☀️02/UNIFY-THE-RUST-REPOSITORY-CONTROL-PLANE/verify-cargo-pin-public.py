"""📌 Compare the Rust public command's selected toolchain to Python's TOML implementation."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys
import tempfile
import tomllib

ticket = Path(__file__).resolve().parent
checkout = next(p for p in ticket.parents if (p / "Cargo.toml").is_file())
generated = ticket / "🗑️generated"
cli = Path(sys.argv[1]).resolve(strict=True)
vectors = next((checkout / "🧰️framework").glob("🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🦀️cargo-grant/🧫️fixtures/🔣️.json"))
triple = platform.machine().replace("arm64", "aarch64") + {"Darwin":"-apple-darwin","Linux":"-unknown-linux-gnu"}[platform.system()]
rows = []
with tempfile.TemporaryDirectory(prefix="cp-", dir=generated) as directory:
    cwd = Path(directory)
    gate = cwd / "gate"
    subprocess.run([generated / "capacity-lock-actor", "--init", gate], check=True)
    probe = cwd / "cargo"
    probe.write_text("#!" + sys.executable + "\nimport json, os\nprint(json.dumps(os.environ.get('RUSTUP_TOOLCHAIN')))\n")
    probe.chmod(0o700)
    env = {k: v for k, v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in {
        "SEMIO_RUN_ID", "SEMIO_RUN_DIRECTORY", "SEMIO_SCHEDULED_JOB", "RUSTUP_TOOLCHAIN"}}
    env.update(SEMIO_TOOL_CARGO=str(probe), SEMIO_HOST_CAPACITY_DIRECTORY=str(gate), SEMIO_HOST_CAPACITY_CORES="1", SEMIO_REPO_PROFILE="1")
    for idx, case in enumerate(json.loads(vectors.read_bytes())["toolchains"]):
        source = case["file"]
        (cwd / "rust-toolchain.toml").write_text(source)
        try:
            raw = tomllib.loads(source).get("toolchain", {}).get("channel")
        except tomllib.TOMLDecodeError:
            raw = None
        expected = raw if isinstance(raw, str) and raw else None
        if expected and re.fullmatch(r"(stable|nightly|beta)(-\d{4}-\d{2}-\d{2})?", expected):
            expected += "-" + triple
        args = [cli, "--repo", checkout, "--lang="+("de" if idx % 2 else "en"), "tools", "exec", "--capture-tool-v1", "--cwd="+str(cwd), "cargo", "--", "build"]
        result = subprocess.run(args, env=env, cwd=checkout, capture_output=True, timeout=30)
        assert result.returncode == 0, (case["name"], result.stderr)
        payload = json.loads(result.stdout)
        actual = json.loads(payload["stdout"])
        assert payload["status"] == 0 and actual == expected, (case["name"], actual, expected)
        assert b"tools.exec.native-admitted" in result.stderr and b"door.runtime" not in result.stderr
        assert not list((gate / "grants").glob("*.json"))
        rows.append({"case": case["name"], "pin": actual})
digest = hashlib.file_digest(cli.open("rb"), "sha256").hexdigest()
(generated / "routes" / ("cargo-pins-"+digest[:12]+".json")).write_text(json.dumps(rows, indent=2))
print(digest, len(rows), "public pin cases")

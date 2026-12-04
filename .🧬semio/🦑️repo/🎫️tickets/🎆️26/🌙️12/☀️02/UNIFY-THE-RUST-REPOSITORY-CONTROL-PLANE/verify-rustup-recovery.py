"""🦀 Check the bootstrap repair against the pinned Rustup process in a private home."""
import argparse
import json
import os
import re
from pathlib import Path
import subprocess
import tempfile

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("root", type=Path)
parser.add_argument("rustup", type=Path)
args = parser.parse_args()
root = args.root.resolve(strict=True)
rustup = args.rustup.resolve(strict=True)
bootstrap = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap"
policy_file = bootstrap / "🧬️schema/🔣️.json"
policy = json.loads(policy_file.read_bytes())["definitions"]["RustupInstallation"]["const"]
script = (bootstrap / "🐚️.sh").read_text()
pin_field = script[script.index("pin_field() {"):script.index("host_pin() {")]
recovery = script[script.index("rustup_attempt_toolchain() {"):script.index("unpack_tar_xz() {")]
channel = re.search(r'^channel = "(nightly-\d{4}-\d{2}-\d{2})"$', (root / "rust-toolchain.toml").read_text(), re.M)[1]
generated = Path(__file__).resolve().parent / "🗑️generated"
with tempfile.TemporaryDirectory(prefix="rustup-proof-", dir=generated) as scratch:
    scope = Path(scratch)
    home = scope / "rustup"
    environment = {**os.environ, "RUSTUP_HOME": str(home), "CARGO_HOME": str(scope / "cargo"),
                   "RUSTUP_AUTO_INSTALL": "0", "RUSTUP_NO_UPDATE_CHECK": "1", "PINS_FILE": str(policy_file),
                   "ACTUAL_RUSTUP": str(rustup)}
    environment.pop("RUSTUP_TOOLCHAIN", None)
    version = subprocess.run([rustup, "--version"], cwd=root, env=environment, capture_output=True, text=True, check=True)
    assert version.stdout.startswith("rustup 1.29.0 "), version.stdout
    status = subprocess.run([rustup, "show"], cwd=root, env=environment, capture_output=True, text=True)
    triple = re.search(r"^Default host: (.+)$", status.stdout, re.M)[1]
    toolchain = f"{channel}-{triple}"
    assert re.fullmatch(policy["attemptToolchain"], toolchain), toolchain
    target = home / "toolchains" / toolchain
    target.mkdir(parents=True)
    (target / "interrupted-component").write_text("private incomplete state\n")
    receipt = home / (policy["attemptPrefix"] + toolchain)
    receipt.write_text(toolchain + "\n")
    sibling = target.parent / "workspace-owned-unrelated"
    sibling.mkdir()
    body = pin_field + recovery + r'''
log() { printf '%s\n' "$*" >&2; }
rustup() {
  if [ "$1 $2" = 'toolchain install' ]; then return 23; fi
  "$ACTUAL_RUSTUP" "$@"
}
install_rustup_toolchain_with_receipt
'''.strip()
    result = subprocess.run(["/bin/bash", "-c", body], cwd=root, env=environment, capture_output=True, text=True, errors="replace")
    assert result.returncode == 23 and "Repairing" in result.stderr, result
    assert not target.exists() and sibling.is_dir() and receipt.read_text() == toolchain + "\n"
    print(f"Pinned Rustup retired {toolchain} alone and kept the interrupted transaction receipt.")

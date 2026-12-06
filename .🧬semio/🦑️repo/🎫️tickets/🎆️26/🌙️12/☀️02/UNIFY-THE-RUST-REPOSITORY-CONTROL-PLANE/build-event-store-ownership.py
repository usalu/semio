"""🧪 Build held-witness event Store and public CLI subjects under the ordinary gate."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

ticket = Path(__file__).resolve().parent
workspace = next(parent for parent in ticket.parents if (parent / "Cargo.toml").is_file())
generated = ticket / "🗑️generated"
tool = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
environment = dict(os.environ, SEMIO_CROSS_CARGO=str(tool.with_name("cargo")))
files = (ticket / "event-store-ownership-materials.txt").read_text().splitlines()


def digest(file):
    return hashlib.sha256(file.read_bytes()).hexdigest()


def witnesses():
    return {path: digest(workspace / path) for path in files}


before = witnesses()
(generated / "routes/event-store-ownership-before.json").write_text(json.dumps(before, ensure_ascii=False, indent=2) + "\n")
for name, arguments in [
    ("event-store-ownership-lib", ["test", "--locked", "-p", "semio-framework-repo-events", "--lib"]),
    ("event-store-ownership-cli", ["build", "--locked", "-p", "semio-framework-repo-cli", "--bin", "repo"]),
]:
    subprocess.run([sys.executable, ticket / "verify-native.py", name, *arguments],
                   env=environment, check=True)
after = witnesses()
if after != before:
    changes = {path: {"before": sha, "after": after[path]} for path, sha in before.items() if sha != after[path]}
    (generated / "routes/event-store-ownership-drift.json").write_text(json.dumps(changes, ensure_ascii=False, indent=2) + "\n")
    raise AssertionError(changes)
cli = generated / "entry/debug/repo"
sha = digest(cli)
final = generated / "cs" / ("event-store-" + sha[:12]) / "repo"
final.parent.mkdir(parents=True, exist_ok=True)
if not final.exists():
    shutil.copy2(cli, final)
    final.chmod(0o555)
assert digest(final) == sha
receipt = generated / "routes/event-store-ownership-cli.json"
receipt.write_text(json.dumps({"binary": str(final), "sha256": sha, "materials": before}, ensure_ascii=False, indent=2) + "\n")
print(final, sha, flush=True)
deps = generated / "entry/debug/deps"
candidate = max(deps.glob("libsemio_framework_repo_events-*.rlib"), key=lambda path: path.stat().st_mtime_ns)
directory = generated / "evl"
directory.mkdir(exist_ok=True)
actor = directory / "rust"
subprocess.run([str(tool), "--edition=2021", str(ticket / "event-store-actor.rs"), "--extern",
                f"semio_framework_repo_events={candidate}", "-L", f"dependency={deps}", "-o", str(actor)], check=True)
subprocess.run([sys.executable, ticket / "verify-event-store-ownership.py",
                workspace / next(path for path in files if path.endswith("🗄️store-ownership.json")), directory, actor], check=True)

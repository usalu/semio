"""🧪 Exercise cold fleet provisioning through an isolated native CLI without a Go binary."""
from hashlib import sha256
import json
import os
from pathlib import Path
import platform
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
checkout = next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
generated = ticket / "🗑️generated"
gate = Path(sys.argv[1]).absolute()
assert not gate.with_name("repo-build").exists()
registry_file = checkout / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json"
registry = json.loads(registry_file.read_bytes())
runtime = registry["runtimes"]["bun"]
machine = json.loads((checkout / ".cache/f/machine.json").read_bytes())
store = os.environ.get("SEMIO_FLEET_STORE_ROOT") or machine["storeRoot"]
target = {"Darwin": "darwin", "Linux": "linux"}[platform.system()]
arch = {"arm64": "arm64", "aarch64": "arm64", "x86_64": "x64"}[platform.machine()]
distribution = next(row for row in runtime["distributions"] if row["platform"] == target
                    and row["arch"] == arch and row["libc"] in ("any", "gnu"))
probe = checkout / "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime/🧪️tests/📜️probe.ts"

with tempfile.TemporaryDirectory(prefix="cold-", dir=generated) as folder:
    root = Path(folder)
    (root / "🧰️framework").symlink_to(checkout / "🧰️framework", target_is_directory=True)
    (root / "package.json").write_text('{"workspaces":[]}')
    (root / "📋️project.json").write_text("{}")
    cache = root / "u"
    environment = dict(os.environ, SEMIO_WORKSPACE_ROOT=str(root), REPO_ROOT=str(root),
                       SEMIO_RUNTIME_CACHE=str(cache), SEMIO_FLEET_STORE_ROOT=str(store),
                       SEMIO_LANGUAGE="en", XDG_DATA_HOME=str(root / "empty-stage0"))
    for name in ("SEMIO_MACHINE_STATE_DIRECTORY", "SEMIO_RUNTIME_MIRROR", "SEMIO_FLEET_FETCH"):
        environment.pop(name, None)
    destination = cache / "bun" / distribution["sha256"]
    executable = destination / "bun"

    first = subprocess.run([gate, probe], env=environment, capture_output=True, text=True, timeout=115)
    assert first.returncode == 2, first.stderr
    assert "Provisioning bun " + runtime["version"] in first.stderr, first.stderr
    assert "Repository build backend unavailable" in first.stderr, first.stderr
    captured = json.loads((destination / ".toolchain.json").read_bytes())
    assert captured["archive"] == distribution["sha256"]
    assert captured["executable"] == sha256(executable.read_bytes()).hexdigest()
    assert captured["bytes"] == executable.stat().st_size
    subprocess.run([executable, "--version"], env=environment, check=True, timeout=10)
    before = executable.stat().st_mtime_ns
    second = subprocess.run([gate, probe], env=environment, capture_output=True, text=True, timeout=10)
    assert second.returncode == 2 and "Provisioning bun" not in second.stderr, second.stderr
    assert executable.stat().st_mtime_ns == before
    assert not list(destination.parent.glob(".prepare-*"))
    print("Verified cold native archive publication and warm reuse without a Go binary.")

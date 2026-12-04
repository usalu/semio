"""🧪 Exercise actual macOS or Linux stage zero, managed compilation, and native publication."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import sys

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("root", type=Path)
parser.add_argument("home", type=Path)
parser.add_argument("capacity", type=Path)
parser.add_argument("node", type=Path)
parser.add_argument("--timeout", type=int, default=3600)
args = parser.parse_args()

root = args.root.resolve(strict=True)
home = args.home.resolve()
capacity = args.capacity.resolve(strict=True)
node = args.node.resolve(strict=True)
actual_home = Path.home()
assert capacity.is_dir() and home != actual_home and not home.exists()
launcher = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules"
stage0 = launcher / "🚀️launcher/📥️install/🟨️.mjs"
verify = launcher / "💻️client/🔌️mcp/📥️installation/✅️verification/🟨️.mjs"
stage = home / ".local/share/semio/launcher/bin"
local = home / ".local/bin"
local.mkdir(parents=True, mode=0o700)
env = os.environ.copy()
for key in list(env):
    if key.startswith(("SEMIO_HOST_CAPACITY_", "SEMIO_TOOL_REPO", "SEMIO_ADMITTED_", "REPO_MCP_", "REPO_CLI_")) or key in {"SEMIO_SCRIPT_CAPABILITIES", "SEMIO_SCRIPT_POLICY", "SEMIO_SCRIPT_PROCESS_INVOCATION", "SEMIO_RUNTIME_CACHE", "REPO_ROOT"}:
        del env[key]
env.update(HOME=str(home), XDG_DATA_HOME=str(home / ".local/share"), XDG_CACHE_HOME=str(home / ".cache"),
           CARGO_HOME=str(Path(os.environ.get("CARGO_HOME", actual_home / ".cargo")).resolve(strict=True)),
           RUSTUP_HOME=str(Path(os.environ.get("RUSTUP_HOME", actual_home / ".rustup")).resolve(strict=True)),
           PATH=os.pathsep.join(map(str, (local, "/usr/bin", "/bin", "/usr/sbin", "/sbin"))),
           SEMIO_HOST_CAPACITY_DIRECTORY=str(capacity), SEMIO_WORKSPACE_ROOT=str(root), SEMIO_LANGUAGE="en", SEMIO_REPO_PROFILE="1")
assert shutil.which("repo", path=env["PATH"]) is None and shutil.which("go", path=env["PATH"]) is None
(local / "node").symlink_to(node)
subprocess.run([node, stage0, stage], cwd=root, env=env, check=True, timeout=100)
seed = stage / "repo"
public = local / "repo"
public.symlink_to(seed)
assert Path(shutil.which("repo", path=env["PATH"])).resolve() == seed
with seed.open("rb") as source:
    print("Seed SHA-256", hashlib.file_digest(source, "sha256").hexdigest(), flush=True)
owned = subprocess.Popen([seed, "run", "repo-mcp:install", "--parallel=1"], cwd=root, env=env, start_new_session=True)
print("Pristine seed phase process", owned.pid, flush=True)


def forward(signum, _frame=None):
    try:
        os.killpg(owned.pid, signum)
    except ProcessLookupError:
        pass


signal.signal(signal.SIGINT, forward)
signal.signal(signal.SIGTERM, forward)
try:
    code = owned.wait(args.timeout)
except subprocess.TimeoutExpired:
    forward(signal.SIGINT)
    try:
        code = owned.wait(30)
    except subprocess.TimeoutExpired:
        forward(signal.SIGKILL)
        code = owned.wait()
if code != 0:
    sys.exit(code if code > 0 else 128 - code)

assert public.is_file() and not public.is_symlink()
verified = subprocess.check_output([node, verify, seed], cwd=root, env=env, text=True, timeout=30).strip()
assert Path(verified) == public
store = home / ".local/share/semio/repo"
active = json.loads((store / "current.json").read_bytes())["generation"]
generation = store / "g" / active
assert not (generation / "repo-build").exists()
subprocess.run([public, "--version", "--lang=en"], cwd=root, env=env, check=True, timeout=30)
print("Verified managed native-only install", active, flush=True)

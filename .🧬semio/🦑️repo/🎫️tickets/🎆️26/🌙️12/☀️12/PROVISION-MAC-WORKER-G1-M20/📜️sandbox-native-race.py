from pathlib import Path
import hashlib
import json
import os
import signal
import subprocess
import tempfile
import time

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
root = Path(tempfile.mkdtemp(prefix="native-race-", dir=generated)).resolve()
tree = root / "tree"
store = root / "store"
tree.mkdir()
assert root.is_relative_to(generated.resolve()) and not tree.is_symlink() and not store.is_symlink()
repo = (generated / "repo-adopt").resolve()
native = Path("/Volumes/semio-store/v1/native/darwin-aarch64/001797148183048-65a43db42886dda4/repo")
assert hashlib.sha256(native.read_bytes()).hexdigest() == "65a43db42886dda4acdf521e2725a15b8f32f5f0bf0d17988983ed6b5668f34f"
environment = {key: value for key, value in os.environ.items() if not key.startswith("SEMIO_FLEET_")}
environment["GIT_OPTIONAL_LOCKS"] = "0"
git = [str(repo), "tools", "exec", "--light", "git", "--", "-C", str(tree), "-c", "core.hooksPath=/dev/null", "-c", "commit.gpgsign=false", "-c", "user.name=Sandbox", "-c", "user.email=sandbox@example.invalid"]
subprocess.run(git + ["init", "-q"], check=True, env=environment, stdout=subprocess.DEVNULL)
assert (tree / ".git").is_dir() and not (tree / ".git").is_symlink()
(tree / "example.txt").write_text("base version\n")
subprocess.run(git + ["add", "--", "example.txt"], check=True, env=environment, stdout=subprocess.DEVNULL)
subprocess.run(git + ["commit", "-q", "-m", "Fixture base"], check=True, env=environment, stdout=subprocess.DEVNULL)
(tree / "example.txt").write_text("local version\n")
subprocess.run([str(generated / "sandbox-store"), str(root), "base-journal"], check=True, env=environment)
assert store.resolve().is_relative_to(root)
command = [str(native), "replica", "join", "--group", "g1", "--origin", "g1-m20", "--store", str(store), "--worktree", str(tree), "--adopt", "--force", "--sample", "10", "--language", "en"]
plan = subprocess.run(command + ["--dry-run"], env=environment, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=180)
(root / "plan.log").write_text(plan.stdout)
assert plan.returncode == 0 and "edited here" in plan.stdout, "fixture did not classify the local edit"
marker = tree / ".cache/f/adopt.json"
injected = False
phase = "not observed"
with (root / "join.log").open("w") as output:
    process = subprocess.Popen(command, env=environment, stdout=output, stderr=subprocess.STDOUT, text=True)
    deadline = time.monotonic() + 120
    while process.poll() is None and time.monotonic() < deadline:
        try:
            state = json.loads(marker.read_text())["step"]
        except (OSError, ValueError, KeyError):
            time.sleep(0.001)
            continue
        if state in ("planned", "saved", "objects", "files", "applied"):
            try:
                os.kill(process.pid, signal.SIGSTOP)
                _, status = os.waitpid(process.pid, os.WUNTRACED)
                if os.WIFSTOPPED(status):
                    phase = json.loads(marker.read_text())["step"]
                    if phase in ("planned", "saved", "objects", "files", "applied"):
                        concurrent = subprocess.run([str(generated / "sandbox-store"), str(root), "append"], env=environment, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, check=True, timeout=60).stdout.strip()
                        injected = True
                    os.kill(process.pid, signal.SIGCONT)
                else:
                    process.returncode = os.waitstatus_to_exitcode(status)
            finally:
                if process.poll() is None:
                    os.kill(process.pid, signal.SIGCONT)
            break
        if state in ("published", "staged", "reported"):
            phase = state
            break
        time.sleep(0.001)
    result = process.wait(timeout=180)
assert injected, "the fixture did not intercept adoption before publication"
fold = subprocess.run([str(generated / "fold-inventory"), str(store), ""], env=environment, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, check=True, timeout=180)
rows = [line.split("\t") for line in fold.stdout.splitlines()]
head = next(row[3] for row in rows if bytes.fromhex(row[0]).decode() == "example.txt")
assert not Path("/Users/ueli/Documents/semio/.cache/f/machine.json").exists()
report = ticket / "📓️sandbox-native-race.md"
assert not report.exists()
report.write_text("# Fleet Binary Concurrent Adoption in a Synthetic Store\n\nThe fixture used a separate Git repository and store under ticket-generated output. It paused only the synthetic adoption process after planning and appended a synthetic fleet edit before resuming it.\n\n" + f"Intercepted phase: `{phase}`. Adoption exit: {result}. Concurrent fleet hash: `{concurrent}`. Final folded hash: `{head}`.\n")
print("sandbox", root, "phase", phase, "join", result, "concurrent retained as head", head == concurrent)

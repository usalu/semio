from pathlib import Path
import hashlib
import json
import os
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
root = Path(tempfile.mkdtemp(prefix="adoption-fixture-", dir=generated)).resolve()
tree = root / "tree"
store = root / "store"
tree.mkdir()
assert root.is_relative_to(generated.resolve()) and not store.is_symlink() and not tree.is_symlink()
repo = (generated / "repo-adopt").resolve()
mode = sys.argv[1] if len(sys.argv) > 1 else "published"
assert mode in ("repaired", "published", "latest")
repaired = mode == "repaired"
native = repo if repaired else Path("/Volumes/semio-store/v1/native/darwin-aarch64/001797148183048-65a43db42886dda4/repo" if mode == "latest" else "/Volumes/semio-store/v1/native/darwin-aarch64/001797144387619-931e6e9b70b24776/repo")
expected = {"repaired": "134c3d687e836aa79158d6e39a685d32c1cc4c7f59a9fab1860f2e7b79d43d6a", "published": "931e6e9b70b24776a89ef1675dbdb649cca252f96280b5515b67851ceb5b1241", "latest": "65a43db42886dda4acdf521e2725a15b8f32f5f0bf0d17988983ed6b5668f34f"}[mode]
assert hashlib.sha256(native.read_bytes()).hexdigest() == expected
environment = {key: value for key, value in os.environ.items() if not key.startswith("SEMIO_FLEET_")}
environment["GIT_OPTIONAL_LOCKS"] = "0"
git = [str(repo), "tools", "exec", "--light", "git", "--", "-C", str(tree), "-c", "core.hooksPath=/dev/null", "-c", "commit.gpgsign=false", "-c", "user.name=Sandbox", "-c", "user.email=sandbox@example.invalid"]
subprocess.run(git + ["init", "-q"], check=True, env=environment, stdout=subprocess.DEVNULL)
assert (tree / ".git").is_dir() and not (tree / ".git").is_symlink()
(tree / "example.txt").write_text("base version\n")
subprocess.run(git + ["add", "--", "example.txt"], check=True, env=environment, stdout=subprocess.DEVNULL)
subprocess.run(git + ["commit", "-q", "-m", "Fixture base"], check=True, env=environment, stdout=subprocess.DEVNULL)
(tree / "example.txt").write_text("local version\n")
(tree / "companion.txt").write_text("local companion\n")
subprocess.run([str(generated / "sandbox-store"), str(root)], check=True, env=environment)
assert store.resolve().is_relative_to(root) and tree.resolve().is_relative_to(root)
command = [str(native), "replica", "join", "--group", "g1", "--origin", "g1-m20", "--store", str(store), "--worktree", str(tree), "--adopt", "--force", "--sample", "10", "--language", "en"]
plan = subprocess.run(command + ["--dry-run"], env=environment, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=180)
(root / "plan.log").write_text(plan.stdout)
fold = [str(generated / "fold-inventory"), str(store), ""]
before = subprocess.run(fold, env=environment, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, check=True, timeout=180)
before_rows = [line.split("\t") for line in before.stdout.splitlines()]
assert any(bytes.fromhex(row[0]).decode() == "example.txt" and row[2] == "put" for row in before_rows)
assert plan.returncode == 0 and "only here" in plan.stdout, "fixture did not reach the intended classification"
result = subprocess.run(command, env=environment, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=180)
(root / "join.log").write_text(result.stdout)
after = subprocess.run(fold, env=environment, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, check=True, timeout=180)
after_rows = [line.split("\t") for line in after.stdout.splitlines()]
before_sha = next(row[3] for row in before_rows if bytes.fromhex(row[0]).decode() == "example.txt")
after_sha = next((row[3] for row in after_rows if bytes.fromhex(row[0]).decode() == "example.txt"), "missing")
events = []
for path in sorted((store / "v1/origins/g1-m20/segments").glob("*.jsonl")):
    events.extend(json.loads(line) for line in path.read_text().splitlines() if line)
published = [event.get("path") for event in events]
reports = list((tree / ".cache/f/lost").glob("adopt-*.json"))
report = json.loads(reports[0].read_text()) if len(reports) == 1 else {}
assert not (Path("/Users/ueli/Documents/semio/.cache/f/machine.json")).exists()
output = ticket / {"repaired": "📓️sandbox-repaired.md", "published": "📓️sandbox-adoption.md", "latest": "📓️sandbox-latest.md"}[mode]
assert not output.exists()
classification = "The dry run reported a conflict and new local work." if "CONFLICT" in plan.stdout else "The dry run did not report a conflict."
output.write_text("# Native Adoption in a Synthetic Store\n\nThe fixture used a separate temporary Git repository and store under the ticket generated directory. The fleet and real checkout were not used as adoption targets. The fixture changed `example.txt` both locally and in its synthetic fleet, and added a local `companion.txt`. An independent store fold confirmed the fleet version before adoption. " + classification + "\n\n" + f"Dry-run exit: {plan.returncode}. Adoption exit: {result.returncode}. Synthetic fleet hash before: `{before_sha}`; after: `{after_sha}`.\n\n" + "Published synthetic paths: `" + ", ".join(str(path) for path in published) + "`.\n\n" + "Synthetic adoption report: `" + json.dumps(report, ensure_ascii=False, separators=(",", ":")) + "`.\n")
print("sandbox", root, "join", result.returncode, "published", published, "conflicts", len(report.get("conflicts", [])))

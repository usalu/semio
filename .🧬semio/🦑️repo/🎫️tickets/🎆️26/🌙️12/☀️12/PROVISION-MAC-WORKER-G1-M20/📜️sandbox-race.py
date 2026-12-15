from pathlib import Path
import os
import subprocess
import tempfile

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
root = Path(tempfile.mkdtemp(prefix="adoption-race-", dir=generated)).resolve()
tree = root / "tree"
tree.mkdir()
assert root.is_relative_to(generated.resolve()) and not tree.is_symlink()
repo = (generated / "repo-adopt").resolve()
environment = {key: value for key, value in os.environ.items() if not key.startswith("SEMIO_FLEET_")}
environment["GIT_OPTIONAL_LOCKS"] = "0"
git = [str(repo), "tools", "exec", "--light", "git", "--", "-C", str(tree), "-c", "core.hooksPath=/dev/null", "-c", "commit.gpgsign=false", "-c", "user.name=Sandbox", "-c", "user.email=sandbox@example.invalid"]
subprocess.run(git + ["init", "-q"], check=True, env=environment, stdout=subprocess.DEVNULL)
assert (tree / ".git").is_dir() and not (tree / ".git").is_symlink()
(tree / "example.txt").write_text("base version\n")
subprocess.run(git + ["add", "--", "example.txt"], check=True, env=environment, stdout=subprocess.DEVNULL)
subprocess.run(git + ["commit", "-q", "-m", "Fixture base"], check=True, env=environment, stdout=subprocess.DEVNULL)
(tree / "example.txt").write_text("local version\n")
subprocess.run([str(generated / "sandbox-store"), str(root), "base"], check=True, env=environment)
assert (root / "store").resolve().is_relative_to(root)
result = subprocess.run([str(generated / "sandbox-race"), str(root)], env=environment, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, timeout=180)
(root / "race.stdout").write_text(result.stdout)
(root / "race.stderr").write_text(result.stderr)
assert result.returncode == 0, "synthetic race did not complete; see generated stderr"
values = dict(line.split("\t", 1) for line in result.stdout.splitlines())
output = ticket / "📓️sandbox-race.md"
assert not output.exists()
output.write_text("# Concurrent Adoption in a Synthetic Store\n\nThe fixture used a separate temporary Git repository and store under ticket-generated output. The local file was edited from the fleet base. A second synthetic fleet edit was appended immediately after adoption planning and before publication.\n\n" + f"Base hash: `{values['before']}`. Concurrent fleet hash: `{values['concurrent']}`. Final folded hash: `{values['after']}`.\n\n" + "Adoption report: `" + values["report"] + "`.\n")
print("sandbox", root, "concurrent retained as head", values["after"] == values["concurrent"])

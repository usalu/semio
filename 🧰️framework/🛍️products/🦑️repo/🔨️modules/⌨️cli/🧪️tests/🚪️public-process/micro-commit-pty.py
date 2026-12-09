import json
import os
from pathlib import Path
import pty
import subprocess
import sys
import tempfile

program, workspace = sys.argv[1:]
fixture = json.load(sys.stdin)
env = {**os.environ, "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": os.devnull, "SEMIO_LANGUAGE": "en", "NO_COLOR": ""}

with tempfile.TemporaryDirectory(prefix="semio-micro-", dir=os.environ.get("SEMIO_TEST_ARTIFACT_DIR")) as folder:
    root = Path(folder)

    def git(*args):
        return subprocess.run(["git", *args], cwd=root, env=env, check=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE).stdout

    def put(files):
        for name, content in files.items():
            path = root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content, encoding="utf-8")

    git("init", "-q", "-b", fixture["branch"])
    for key, value in (("user.name", "Fixture"), ("user.email", "u@example.com"), ("commit.gpgsign", "false"), ("core.hooksPath", os.devnull)):
        git("config", "--local", key, value)
    put(fixture["base"])
    git("add", "-A")
    git("commit", "-q", "-m", "base")
    git("commit", "-q", "--allow-empty", "-m", fixture["wipSubject"])
    for row in fixture["commits"]:
        put(row["files"])
        git("add", "-A")
        git("commit", "-q", "-m", row["subject"], "-m", row["body"])
    contributor = root / ".🧬semio/🦑️repo/🧑️‍💻️devs/ueli"
    contributor.mkdir(parents=True)
    (contributor / "🧑️‍💻️contributor.json").write_text(json.dumps(fixture["contributor"]), encoding="utf-8")
    (contributor / "micro-commit.json").write_text('{"level":"prepare-only"}', encoding="utf-8")
    put(fixture["staged"]["files"])
    git("add", "--", *fixture["staged"]["files"])
    before = git("diff", "--cached", "--name-only")

    master, slave = pty.openpty()
    try:
        child = subprocess.Popen([program, "--repo", str(root), "micro-commit", "prepare"], cwd=workspace, env=env, stdin=subprocess.PIPE, stdout=slave, stderr=subprocess.PIPE)
        os.close(slave)
        _, stderr = child.communicate(("\n".join(fixture["staged"]["bullets"]) + "\n").encode(), timeout=60)
        output = os.read(master, 65536).decode().replace("\r\n", "\n")
    finally:
        os.close(master)
    assert child.returncode == 0, (child.returncode, output, stderr.decode())
    for bullet in fixture["staged"]["bullets"]:
        assert bullet in output, output
    assert "📊️metric" in output and "Signed-off-by:" in output, output
    assert git("diff", "--cached", "--name-only") == before

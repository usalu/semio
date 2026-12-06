"""Verify ordinary Stage lock on a staged non-Cargo change."""

import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile

ticket = Path(__file__).parent
root = next(parent for parent in ticket.parents if (parent / "Cargo.toml").is_file())
candidate, reference, scratch = [Path(argument).resolve(strict=True) for argument in sys.argv[1:]]
environment = dict(os.environ, SEMIO_REPO_PROFILE="1")
environment.pop("SEMIO_LAND_CACHE", None)
wrapped = os.environ.get("SEMIO_PROOF_WRAPPED_STAGE_LOCK") == "1"
modules = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
texts = json.loads((modules / "🚉️land/🎭️stage-run/📖️texts/🔣️.json").read_bytes())["messages"]["none.lock"]

def run(repo, language, stage, wrap=False):
    prefix = ["build", "--tool", "semio"] if wrap else []
    with subprocess.Popen([repo, "--repo", root, f"--lang={language}", *prefix, "stage", "lock", stage, "--json"],
                          cwd=root, env=environment, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                          start_new_session=os.name == "posix",
                          creationflags=subprocess.CREATE_NEW_PROCESS_GROUP if os.name == "nt" else 0) as owned:
        try:
            stdout, stderr = owned.communicate(timeout=240)
        except (subprocess.TimeoutExpired, KeyboardInterrupt):
            owned.send_signal(signal.CTRL_BREAK_EVENT if os.name == "nt" else signal.SIGINT)
            owned.communicate(timeout=15)
            raise
    assert owned.returncode == 0, (stdout, stderr)
    verdict = json.loads(stdout)
    del verdict["seconds"]
    return verdict, stderr

with tempfile.TemporaryDirectory(prefix="sl-default-", dir=scratch) as area:
    stage = Path(area)
    (stage / "tree").mkdir()
    (stage / "tree" / "guide.md").write_text("Staged documentation.\n")
    (stage / "stage.json").write_text(json.dumps({
        "version": 1, "id": "default", "lane": "evidence", "title": "No Cargo changes", "bases": {}, "deletes": []
    }))
    originals = {path: path.read_bytes() for path in [stage / "stage.json", stage / "tree" / "guide.md"]}
    for language in ("en", "de"):
        expected, retained = run(reference, language, stage)
        actual, native = run(candidate, language, stage, wrapped)
        assert actual == expected
        assert actual["status"] == "passed" and actual["overlay"] == "" and actual["lines"] == [texts[language]]
        assert b"\tdoor.runtime\t" in retained
        assert b"\tstage.lock.native\t" in native and b"\tdoor.runtime\t" not in native, native
        assert b"\tstage.lock.cargo\t" not in native
        assert all(path.read_bytes() == bytes_ for path, bytes_ in originals.items())
        print(language, actual, flush=True)

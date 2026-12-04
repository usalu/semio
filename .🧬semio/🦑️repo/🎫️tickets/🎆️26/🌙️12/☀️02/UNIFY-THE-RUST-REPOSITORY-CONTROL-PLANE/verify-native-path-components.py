"""Check each native Go plan against the host path model."""
from pathlib import Path, PurePosixPath, PureWindowsPath
import json
import os
from planner_workspace import mutable_candidate, run as run_planner
import sys

binary = sys.argv[1]
root = Path.cwd()
with mutable_candidate() as staged:
    location = staged / "path-components" if staged else Path(__file__).resolve().parent / "🗑️generated" / "path-components"
    module = location / "pkg"
    module.mkdir(parents=True, exist_ok=True)
    (module / "go.mod").write_text("module example.test/components\n\ngo 1.21\n")
    fixture = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧪️tests/native-path-components.json"
    for row in json.loads(fixture.read_text()):
        assert PurePosixPath(row["raw"]).as_posix() == row["posix"]
        assert PureWindowsPath(row["raw"]).as_posix() == row["windows"]
        if "direct" in row:
            for host in ("posix", "windows"):
                assert PurePosixPath(row[host]).match("**/tests/*/*.rs") == row["direct"][host]
            continue
        path = location / row["raw"]
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("package sample\n")
        expected = path.relative_to(staged or root).as_posix()
        package = path.parent.relative_to(module).as_posix()
        args = ["test-file", "--lang=en", "--affected", "--dry-run", "--json", "--", str(path)]
        result = run_planner([binary, *args], candidate_root=staged, env={**os.environ,"SEMIO_REPO_PROFILE":"1"}, check=True, capture_output=True)
        route, = json.loads(result.stdout)["files"]
        assert route["file"] == expected, (route["file"], expected)
        assert route["selection"]["arguments"] == ["test", "." if package == "." else "./" + package]
        assert b"\tcli.native.served\t" in result.stderr
        print(row["raw"], "ok", flush=True)

"""🧪 Verify the public dry-run hands feature case adapters to their owner."""

import os
from pathlib import Path
import subprocess
import sys
from tempfile import mkdtemp

root = Path.cwd()
binary, area = map(Path, sys.argv[1:3])
area.mkdir(parents=True, exist_ok=True)
area = Path(mkdtemp(prefix="case-", dir=area))
case = area / "🧪️tests/🔬️routing"
case.mkdir(parents=True, exist_ok=True)
(area / "go.mod").write_text("module local.invalid/case-guard\n")
(area / "Cargo.toml").write_text(
    '[workspace]\n[package]\nname = "case-guard"\nversion = "0.1.0"\n'
    '[[test]]\nname = "routing"\npath = "🧪️tests/🔬️routing/🦀️.rs"\n',
    encoding="utf-8",
)
(case / "🦀️.rs").write_text("")
(case / "🐹️.go").write_text("package routing\n")
environment = {**os.environ, "SEMIO_LANGUAGE": "en", "SEMIO_REPO_PROFILE": "1"}
environment.pop("SEMIO_SOURCE_SNAPSHOT_MODE", None)
tracked = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🧾️yaml/🧪️tests/🔁️codec-roundtrip"

def plan(directory, name, feature):
    results = subprocess.run(
        [binary, "--repo", root, "test-file", "--dry-run", "--json", name],
        cwd=directory, env=environment, capture_output=True, timeout=100,
    )
    active = any(b"\tcli.native.served\t" in line and line.endswith(b"\ttest-file") for line in results.stderr.splitlines())
    assert active == (not feature), (directory, name, results.stderr.decode())
    if not feature:
        assert results.returncode == 0, results.stderr.decode()
    print(directory.name, name, results.returncode, "case" if feature else "direct", flush=True)

for name in ("🦀️.rs", "🐹️.go"):
    plan(case, name, False)
(case / "🥒️.feature").write_text("Feature: Routing\n", encoding="utf-8")
for name in ("🦀️.rs", "🐹️.go"):
    plan(case, name, True)
    assert (tracked / "🥒️.feature").is_file()
    plan(tracked, name, True)

"""🧪 Compare public Cargo test-file plans with real Cargo target discovery."""

import json
import os
from pathlib import Path
import subprocess
import sys
from tempfile import mkdtemp

root = Path.cwd()
binary, cargo, area = map(Path, sys.argv[1:4])
area.mkdir(parents=True, exist_ok=True)
area = Path(mkdtemp(prefix="metadata-", dir=area))
fixtures = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧭️runner/🧪️tests/🧫️fixtures/direct-native.json"
environment = {
    **os.environ,
    "SEMIO_REPO_PROFILE": "1",
    "SEMIO_LANGUAGE": "de",
    "RUSTC": str(cargo.with_name("rustc")),
    "CARGO_TARGET_DIR": str(area / "target"),
    "CARGO_INCREMENTAL": "0",
}
environment.pop("SEMIO_SOURCE_SNAPSHOT_MODE", None)
oracle = {**environment, "RUSTC_WRAPPER": "", "RUSTC_WORKSPACE_WRAPPER": ""}

for index, fixture in enumerate(json.loads(fixtures.read_text(encoding="utf-8"))["cargo"]):
    source = fixture["file"]
    if source not in fixture["files"]:
        continue
    workspace = area / str(index)
    for path, content in fixture["files"].items():
        file = workspace / path
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(content, encoding="utf-8")
    file = workspace / source
    manifest = workspace / "isolated/Cargo.toml"
    metadata = subprocess.run(
        [cargo, "metadata", "--offline", "--format-version=1", "--no-deps", "--manifest-path", manifest],
        cwd=manifest.parent, capture_output=True, env=oracle, timeout=30, check=True,
    )
    targets = json.loads(metadata.stdout)["packages"][0]["targets"]
    route = subprocess.run(
        [binary, "--repo", root, "test-file", "--dry-run", "--json", "--lang=de", file],
        cwd=file.parent, capture_output=True, env=environment, timeout=70,
    )
    expected = fixture.get("selection")
    native = any(b"\tcli.native.served\t" in line for line in route.stderr.splitlines())
    assert native == (not fixture.get("deferred", False)), route.stderr.decode()
    if expected:
        assert route.returncode == 0, route.stderr.decode()
        selected = json.loads(route.stdout)["files"][0]["selection"]
        assert selected["arguments"] == expected["arguments"], selected
        if fixture.get("moduleOwners"):
            listing = subprocess.run(
                [cargo, "test", "--offline", "--lib", "--", "--list"],
                cwd=manifest.parent, capture_output=True, env=oracle, timeout=40,
            )
            assert listing.returncode == 0, listing.stderr.decode()
            assert b"checks::sample::sample: test" in listing.stdout, listing.stdout.decode()
        else:
            assert any(row["name"] == (expected["target"] or expected["crate"]) and Path(row["src_path"]) == file for row in targets), targets
    else:
        assert not any(Path(row["src_path"]) == file and row["test"] for row in targets), targets
        assert route.returncode == 2 and "ließ sich kein Cargo-Testziel nachweisen" in route.stderr.decode(), route.stderr.decode()
    print(index, source, route.returncode, "native" if native else "owned", flush=True)

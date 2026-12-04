"""🧪️ Verify native workspace planning against Cargo metadata and compiled test harnesses."""

import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time
import tomllib

gate, candidate, live_metadata = map(Path, sys.argv[1:4])
mode = sys.argv[4]
rustc = Path(sys.argv[5]).resolve(strict=True)
root = Path.cwd()
generated = Path(__file__).parent / "🗑️generated"
domain = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧭️runner/🗂️workspace"
fixture = json.loads((domain / "🧪️tests/🧫️fixtures/🔣️.json").read_text())


def plan(file, language):
    args = [candidate, str(root), language, file] if mode == "leaf" else [
        candidate, "test-file", "--dry-run", "--json", f"--lang={language}", file,
    ]
    start = time.perf_counter()
    result = subprocess.run(args, cwd=root, env={**os.environ, "SEMIO_REPO_PROFILE": "1"}, capture_output=True, text=True, timeout=60)
    if mode == "public":
        assert "\tcli.native.served\t" in result.stderr, result.stderr
    return result, round((time.perf_counter() - start) * 1000, 3)


def cargo(args, extra):
    result = subprocess.run([gate, "tools", "exec", "--light", "cargo", "--", *args], cwd=root,
                            env={**os.environ, **extra}, capture_output=True, text=True, timeout=300)
    assert result.returncode == 0, (result.stderr, result.stdout)
    return result


with tempfile.TemporaryDirectory(prefix="cw-",dir=generated) as scratch:
    work = Path(scratch)
    for path, contents in fixture["files"].items():
        file = work / path
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(contents, encoding="utf-8")
    manifest = str(work / "Cargo.toml")
    extra = {"CARGO_TARGET_DIR": str(work / "out"), "CARGO_INCREMENTAL": "0", "RUSTC": str(rustc), "RUSTC_WRAPPER": "", "RUSTC_WORKSPACE_WRAPPER": ""}
    metadata = json.loads(cargo(["metadata", "--offline", "--no-deps", "--format-version=1", "--manifest-path", manifest], extra).stdout)
    packages = {row["name"]: row for row in metadata["packages"]}
    assert set(packages) == {"workspace-main", "workspace-companion", "workspace-support"}
    compile = cargo(["test", "--offline", "--workspace", "--no-run", "--message-format=json", "--manifest-path", manifest], extra)
    listings = {}
    for line in compile.stdout.splitlines():
        if not line.startswith("{"):
            continue
        row = json.loads(line)
        if row.get("reason") != "compiler-artifact" or not row.get("executable") or not row["profile"]["test"]:
            continue
        package = next(name for name, metadata in packages.items() if metadata["id"] == row["package_id"])
        target = row["target"]
        listed = subprocess.run([row["executable"], "--list"], cwd=work, capture_output=True, text=True, timeout=10, check=True)
        listings[(package, target["kind"][0], target["name"])] = listed.stdout.splitlines()
    assert "own::selected_library_module: test" in listings["workspace-main", "lib", "workspace_main"]
    assert "selected::selected_integration_module: test" in listings["workspace-main", "test", "owned"]
    assert "implicit_case: test" in listings["workspace-main", "test", "implicit"]
    assert "alternate::selected_shared_module: test" in listings["workspace-main", "lib", "workspace_main"]
    assert "alternate::selected_shared_module: test" in listings["workspace-companion", "lib", "workspace_companion"]
    assert "implicit_workspace_member: test" in listings["workspace-support", "lib", "workspace_support"]
    assert "fallback::default_feature_branch: test" in listings["workspace-main", "lib", "workspace_main"]
    assert not any(any(name in line for name in ("selected_conditional_module", "uncompiled_test", "optional_feature_branch")) for lines in listings.values() for line in lines)
    enabled = cargo(["test", "--offline", "-p", "workspace-main", "--lib", "--features", "opt_in", "--manifest-path", manifest, "--", "--list"], extra)
    assert "fallback::optional_feature_branch: test" in enabled.stdout and "conditional::selected_conditional_module: test" in enabled.stdout
    for case in fixture["cases"]:
        file = (work / case["file"]).relative_to(root)
        for language in ("en", "de"):
            result, elapsed = plan(str(file), language)
            if "refusal" in case:
                assert result.returncode == 2, (case, result.stdout, result.stderr)
                assert case.get("targets", "") in result.stderr, result.stderr
                if case["refusal"] == "runner.cargo-target":
                    assert ("verify a Cargo test target" in result.stderr if language == "en" else "kein Cargo-Testziel" in result.stderr), result.stderr
            else:
                assert result.returncode == 0, (case, result.stdout, result.stderr)
                observed = json.loads(result.stdout)["files"][0]["selection"]
                assert (observed["crate"], observed["kind"], observed["target"]) == (case["crate"], case["kind"], case["target"]), observed
                assert root / observed["manifest"] == Path(packages[case["crate"]]["manifest_path"]), observed
            print(case["file"], language, elapsed, result.returncode, flush=True)

checkout = json.loads(live_metadata.read_text())
authored = tomllib.loads((root / "Cargo.toml").read_text())["workspace"]["members"]
members = {Path(row["manifest_path"]).parent.relative_to(root).as_posix() for row in checkout["packages"]}
assert members == set(authored), (set(authored) - members, members - set(authored))
crate = next(row for row in checkout["packages"] if row["name"] == "semio-framework-repo-todos")
target = next(row for row in crate["targets"] if row["kind"] == ["lib"] and row["test"])
source = Path(target["src_path"]).resolve(strict=True)
tracked = source.parent / "🧪️tests/🔬️unit/🦀️.rs"
assert '#[cfg(test)]\n#[path = "./🧪️tests/🔬️unit/🦀️.rs"]\nmod tests;' in source.read_text()
times = []
for _ in range(5):
    result, elapsed = plan(str(tracked.relative_to(root)), "en")
    assert result.returncode == 0, (result.stdout, result.stderr)
    selection = json.loads(result.stdout)["files"][0]["selection"]
    assert selection["arguments"][-4:] == ["test","-p",crate["name"],"--lib"], selection
    assert root / selection["manifest"] == Path(crate["manifest_path"]), selection
    times.append(elapsed)
print(json.dumps({"candidate": hashlib.sha256(candidate.read_bytes()).hexdigest(), "cargoMembers":len(members),"target":str(tracked),"timesMs":times}),flush=True)

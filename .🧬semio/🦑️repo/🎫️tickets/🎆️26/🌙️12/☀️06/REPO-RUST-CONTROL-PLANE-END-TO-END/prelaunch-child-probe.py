"""🛫 Link the live prelaunch module to exact release dependencies and exercise its real child process."""
from pathlib import Path
import json
import os
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
prelaunch = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛫️prelaunch").resolve(strict=True)
compiler, sdk, lane = (Path(arg).resolve(strict=True) for arg in sys.argv[1:4])

def archive(directory, crate, fingerprint):
    return (lane / directory / fingerprint / "out" / f"lib{crate}-{fingerprint}.rlib").resolve(strict=True)

context = archive("semio-framework-repo-cli-launcher-context", "semio_framework_repo_cli_launcher_context", "ecdd0d6744db2e74")
serde_json = archive("serde_json", "serde_json", "4996d5e773674368")
target = Path(subprocess.check_output([compiler, "--print", "target-libdir"], text=True).strip())
cases = json.loads((prelaunch / "🧪️tests/🧫️fixtures/child-exit.json").read_text())
source = (ticket / "prelaunch-child-probe.rs").read_text()
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="prelaunch-child-", dir=generated) as directory:
    work = Path(directory)
    source_file, executable = work / "probe.rs", work / "probe"
    source_file.write_text(source.replace("PRELAUNCH_PATH", json.dumps(str(prelaunch / "🦀️.rs"), ensure_ascii=False)))
    env = {**os.environ, "SDKROOT": str(sdk), "TMPDIR": str(work), "SEMIO_TEST_ARTIFACT_DIR": str(work)}
    search = ["-Ldependency=" + str(path) for path in sorted(lane.glob("*/*/out")) if path.is_dir()]
    externs = [f"--extern={name}={path}"
               for name, archive_path in (("semio_framework_repo_cli_launcher_context", context), ("serde_json", serde_json))
               for path in (archive_path, archive_path.with_suffix(".rmeta").resolve(strict=True))]
    command = [compiler, "--edition=2021", "-Cdebuginfo=0", "-Zunstable-options", "-Clinker-flavor=darwin-lld",
               "-Clinker=" + str(target.parent / "bin/rust-lld"), *search, *externs]
    if "--unit" in sys.argv[4:]:
        unit = work / "unit"
        compiled = subprocess.run([*command, "--crate-name", "repo_prelaunch", "--test",
                                   prelaunch / "🦀️.rs", "-o", unit], env=env, timeout=30)
        if compiled.returncode:
            raise SystemExit(compiled.returncode)
        subprocess.run([unit], env=env, check=True, timeout=15)
    compiled = subprocess.run([*command, source_file, "-o", executable], env=env, timeout=30)
    if compiled.returncode:
        raise SystemExit(compiled.returncode)
    sqlite = sqlite3.connect(":memory:")
    failures = 0
    for case in cases:
        row = json.dumps(case)
        expected = sqlite.execute("""
            WITH fixture AS (SELECT json(?) AS value)
            SELECT CASE WHEN value->>'cancel' <> 'none' OR value->>'code' = 130 THEN 130
                        WHEN value->>'errors' > 0 THEN 1
                        WHEN value->>'code' = 0 AND value->>'finish' = 1 THEN 0
                        ELSE 75 END FROM fixture
        """, (row,)).fetchone()[0]
        assert case["expected"] == expected, case
        checkout = work / case["name"]
        member = checkout / "fixture" / "member"
        member.mkdir(parents=True)
        (checkout / "Cargo.toml").write_text('[workspace]\nmembers = [\n  "fixture/member",\n]\n')
        (member / "Cargo.toml").write_text('[package]\nname = "fixture"\n')
        case_file = checkout / "case.json"
        case_file.write_text(row)
        try:
            result = subprocess.run([executable], env={**env, "PRELAUNCH_FIXTURE": str(case_file),
                                    "PRELAUNCH_FIXTURE_ROOT": str(checkout)}, capture_output=True, text=True, timeout=3)
            assert result.returncode == expected, (result.returncode, result.stdout, result.stderr)
            assert (checkout / "child-started").exists() == (case["cancel"] != "before")
            if case["diagnostic"]:
                assert case["diagnostic"] in result.stderr, result.stderr
            if expected == 75 and case["code"]:
                assert str(case["code"]) in result.stdout, result.stdout
        except (AssertionError, subprocess.TimeoutExpired) as error:
            print("FAIL", case["name"], error)
            failures += 1
        else:
            print("PASS", case["name"])
    raise SystemExit(int(failures > 0))

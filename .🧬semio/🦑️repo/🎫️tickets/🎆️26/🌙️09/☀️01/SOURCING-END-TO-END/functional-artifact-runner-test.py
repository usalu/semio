from pathlib import Path
import os
import shutil
import subprocess
import tempfile

root = Path(__file__).resolve().parent
parent = root / "🗑️generated"
parent.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="binding-fixture-", dir=parent) as tmp:
    temp = Path(tmp)
    repo = temp / "repo"
    bun = temp / "bun"
    log = temp / "calls"
    repo.write_text("""#!/bin/sh
if [ "$1" = tools ] && [ "$2" = list ]; then printf 'bun x y %s\n' "$FAKE_BUN"; exit 0; fi
[ "$1" = capacity ] || exit 99
shift 4
exec "$@"
""")
    bun.write_text("""#!/bin/sh
if [ "${1##*/}" = functional-artifact-binding.ts ]; then
  echo "$2" >> "$FAKE_LOG"
  [ "$2" != "$FAIL_PHASE" ] || exit 1
  if [ "$2" = verdicts ]; then [ -f "$3" ] && grep -q 'de: step' "$3" || exit 1; fi
  exit 0
fi
[ "${STEPS+x}" != x ] || exit 10
[ "$2 $3" = 'en de' ] || exit 11
echo suite >> "$FAKE_LOG"
mkdir -p "$JOURNEY_ARTIFACTS"
if [ "${JOURNEY:-}" = "${MISSING_VERDICTS:-none}" ]; then
  :
elif [ "${JOURNEY:-}" = "${FAIL_VERDICTS:-none}" ]; then
  printf '[{"step":"en: step","pass":true,"evidence":{}}]\n' > "$JOURNEY_ARTIFACTS/$JOURNEY.json"
else
  printf '[{"step":"en: step","pass":true,"evidence":{}},{"step":"de: step","pass":true,"evidence":{}}]\n' > "$JOURNEY_ARTIFACTS/$JOURNEY.json"
fi
[ "${JOURNEY:-}" != "${FAIL_SUITE:-none}" ]
""")
    repo.chmod(0o755)
    bun.chmod(0o755)
    env = dict(os.environ, PATH=str(temp) + os.pathsep + os.environ["PATH"], FAKE_BUN=str(bun), FAKE_LOG=str(log), FAIL_PHASE="none", SOURCING_ACTIVATION_ACTION="refresh", LANGS="en de", STEPS="filtered", JOURNEY_OUTPUT=str(temp / "out"))
    result = subprocess.run(["sh", str(root / "run-all-journeys.sh")], env=env, capture_output=True, text=True)
    assert result.returncode == 0, (result.returncode, result.stdout, result.stderr)
    calls = log.read_text().splitlines()
    assert calls.count("init") == 1 and calls.count("check") == 12 and calls.count("suite") == 6, calls
    summary = (Path(env["JOURNEY_OUTPUT"]) / "summary.txt").read_text().splitlines()
    assert sum(line.endswith("boundary before passed") for line in summary) == 6
    assert sum(line.endswith("boundary after passed") for line in summary) == 6
    assert sum(line.endswith("verdicts passed") for line in summary) == 6
    log.unlink()
    env["JOURNEY_OUTPUT"] = str(temp / "missing-language")
    env["FAIL_VERDICTS"] = "editing"
    result = subprocess.run(["sh", str(root / "run-all-journeys.sh")], env=env, capture_output=True, text=True)
    assert result.returncode != 0
    calls = log.read_text().splitlines()
    assert calls.count("check") == 12 and calls.count("suite") == 6 and calls.count("verdicts") == 6
    summary = (Path(env["JOURNEY_OUTPUT"]) / "summary.txt").read_text().splitlines()
    assert "editing boundary after passed" in summary and "editing verdicts failed" in summary
    del env["FAIL_VERDICTS"]
    env["JOURNEY_OUTPUT"] = str(temp / "missing-verdict")
    env["MISSING_VERDICTS"] = "history"
    result = subprocess.run(["sh", str(root / "run-all-journeys.sh")], env=env, capture_output=True, text=True)
    assert result.returncode != 0
    assert "history verdicts failed" in (Path(env["JOURNEY_OUTPUT"]) / "summary.txt").read_text().splitlines()
    del env["MISSING_VERDICTS"]
    log.unlink()
    env["JOURNEY_OUTPUT"] = str(temp / "failed-suite")
    env["FAIL_SUITE"] = "editing"
    result = subprocess.run(["sh", str(root / "run-all-journeys.sh")], env=env, capture_output=True, text=True)
    assert result.returncode != 0
    calls = log.read_text().splitlines()
    assert calls.count("check") == 12 and calls.count("suite") == 6
    summary = (Path(env["JOURNEY_OUTPUT"]) / "summary.txt").read_text().splitlines()
    assert "editing boundary after passed" in summary and "editing exit 1" in summary
    log.unlink()
    del env["FAIL_SUITE"]
    env["JOURNEY_OUTPUT"] = str(temp / "existing-verdict")
    existing = Path(env["JOURNEY_OUTPUT"]) / "editing" / "editing.json"
    existing.parent.mkdir(parents=True)
    existing.write_bytes(b"preserved stale bytes")
    result = subprocess.run(["sh", str(root / "run-all-journeys.sh")], env=env, capture_output=True, text=True)
    assert result.returncode != 0 and existing.read_bytes() == b"preserved stale bytes"
    assert "editing verdict already exists" in (Path(env["JOURNEY_OUTPUT"]) / "summary.txt").read_text().splitlines()
    assert log.read_text().splitlines().count("suite") == 5
    log.unlink()
    env["JOURNEY_OUTPUT"] = str(temp / "dangling-verdict")
    dangling = Path(env["JOURNEY_OUTPUT"]) / "editing" / "editing.json"
    dangling.parent.mkdir(parents=True)
    dangling.symlink_to("missing-target")
    result = subprocess.run(["sh", str(root / "run-all-journeys.sh")], env=env, capture_output=True, text=True)
    assert result.returncode != 0 and dangling.is_symlink() and os.readlink(dangling) == "missing-target"
    assert "editing verdict already exists" in (Path(env["JOURNEY_OUTPUT"]) / "summary.txt").read_text().splitlines()
    assert log.read_text().splitlines().count("suite") == 5
    log.unlink()
    env["JOURNEY_OUTPUT"] = str(temp / "failed-boundary")
    env["FAIL_PHASE"] = "check"
    result = subprocess.run(["sh", str(root / "run-all-journeys.sh")], env=env, capture_output=True, text=True)
    assert result.returncode != 0 and log.read_text().splitlines().count("suite") == 0
    result = subprocess.run(["sh", str(root / "run-all-journeys.sh"), "editing"], env=env, capture_output=True, text=True)
    assert result.returncode != 0
    log.unlink()
    env["FAIL_PHASE"] = "none"
    env["JOURNEY_OUTPUT"] = str(temp / "existing-summary")
    previous_summary = Path(env["JOURNEY_OUTPUT"]) / "summary.txt"
    previous_summary.parent.mkdir()
    previous_summary.write_bytes(b"preserved prior summary")
    result = subprocess.run(["sh", str(root / "run-all-journeys.sh")], env=env, capture_output=True, text=True)
    assert result.returncode != 0 and not log.exists()
    assert previous_summary.read_bytes() == b"preserved prior summary"
    env["SOURCING_ACTIVATION_ACTION"] = "launch"
    env["JOURNEY_OUTPUT"] = str(temp / "launch")
    result = subprocess.run(["sh", str(root / "run-all-journeys.sh")], env=env, capture_output=True, text=True)
    assert result.returncode == 0, (result.stdout, result.stderr)
    summary = (Path(env["JOURNEY_OUTPUT"]) / "summary.txt").read_text().splitlines()
    assert sum(line.endswith("boundary before passed") for line in summary) == 6
    assert sum(line.endswith("boundary after passed") for line in summary) == 6
    assert sum(line.endswith("verdicts passed") for line in summary) == 6
    env["JOURNEY_OUTPUT"] = str(temp / "launch-filtered")
    assert subprocess.run(["sh", str(root / "run-all-journeys.sh"), "editing"], env=env, capture_output=True).returncode != 0
print("functional runner fixtures passed")

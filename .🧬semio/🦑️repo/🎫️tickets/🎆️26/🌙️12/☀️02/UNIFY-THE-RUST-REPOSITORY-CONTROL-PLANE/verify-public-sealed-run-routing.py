"""Verify the published native Rust route leaves a held source clean with absent or oversized machine state."""
import argparse
from hashlib import file_digest
import json
import os
from pathlib import Path
import re
import shutil
import subprocess


def digest(path):
    with path.open("rb") as stream:
        return file_digest(stream, "sha256").hexdigest()


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("binary", type=Path)
parser.add_argument("source", type=Path)
parser.add_argument("--capacity-directory", type=Path, required=True)
parser.add_argument("--output", type=Path, required=True)
args = parser.parse_args()
binary, source = args.binary.resolve(strict=True), args.source.resolve(strict=True)
receipt = json.loads(binary.with_name("release-source.json").read_bytes())
source_receipt = json.loads((source / ".snapshot.json").read_bytes())
assert receipt["source"] == source_receipt["digest"] == digest(source / ".snapshot.rows")
assert digest(binary) == receipt["binary"]["sha256"]
case = args.output.resolve()
case.mkdir(parents=True, exist_ok=False)
assert len(str(case).encode("utf-16-le")) // 2 > 120

policy_path = "🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record/🧬️schema/🔣️.json"
policy = json.loads((source / policy_path).read_bytes())["definitions"]["Policy"]["const"]
directory = source.parent.parent.joinpath(*policy["directory"])
source_cache = source / policy["directory"][0]
before = set(source_cache.rglob("*"))
reports = []

for language, declared in (("en", None), ("de", str(case))):
    environment = {
        **os.environ,
        "SEMIO_WORKSPACE_ROOT": str(source),
        "SEMIO_REPO_PROFILE": "1",
        "SEMIO_HOST_CAPACITY_DIRECTORY": str(args.capacity_directory.resolve(strict=True)),
    }
    environment.pop("SEMIO_MACHINE_STATE_DIRECTORY", None)
    if declared is not None:
        environment["SEMIO_MACHINE_STATE_DIRECTORY"] = declared
    argv = [str(binary), f"--lang={language}", "tools", "verify", "rust"]
    run = subprocess.run(argv, env=environment, cwd=source, capture_output=True, text=True, timeout=120)
    assert run.returncode == 0 and "nightly-2026-07-20" in run.stdout, run
    assert "tools.verify.native-version.served" in run.stderr, run
    record_id = re.search(r"^Run (\S+):", run.stderr, re.MULTILINE).group(1)
    assert re.fullmatch(policy["idPattern"], record_id), record_id
    run_dir = directory / record_id
    record = json.loads((run_dir / policy["recordFile"]).read_bytes())
    assert record["id"] == record_id and record["exitCode"] == 0 and record["state"] == "finished", record
    assert (run_dir / policy["outputFile"]).is_file()
    assert set(source_cache.rglob("*")) == before
    shutil.move(str(run_dir), case)
    reports.append({"locale": language, "declared": declared, "originalRunDirectory": str(run_dir), "run": record})

assert set(source_cache.rglob("*")) == before
assert digest(source / ".snapshot.rows") == source_receipt["digest"]
proof = {"sourceDigest": source_receipt["digest"], "binaryDigest": digest(binary), "reports": reports}
(case / "report.json").write_text(json.dumps(proof, ensure_ascii=False, indent=2) + "\n")
print(json.dumps(proof, ensure_ascii=False))

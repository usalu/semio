"""Verify the exact Rust checkpoint reader, bounded document port and native option parser."""

from hashlib import file_digest
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile


ticket = Path(__file__).parent.resolve()
compiler, sdk, capsule, status, snapshot_path, record_schema, command_status, generator, generator_cwd = (
    Path(arg).resolve(strict=True) for arg in sys.argv[1:]
)
fixture = json.loads((status / "🧪️tests/pressure-history.json").read_bytes())
warden = status.parent.parent / "🛡️warden/🧬️schema/🔣️.json"
schema = json.loads(warden.read_bytes())
policy = schema["definitions"]["PressureCheckpointPolicy"]["const"]
with sqlite3.connect(":memory:") as db:
    expected = [at for at, in db.execute("""
        SELECT value->>'atMs' AS at FROM json_each(:slots)
        WHERE value->>'storage' = 'regular' AND value->>'level' = value->>'slotLevel'
          AND at <= :now AND (at / :interval) % :buckets = value->>'bucket'
        ORDER BY at DESC
    """, {"slots": json.dumps(fixture["slots"]), "now": fixture["nowMs"],
          "interval": policy["bucketMilliseconds"], "buckets": policy["buckets"]})]
    assert expected == fixture["expectedAtMs"], expected

files = capsule / "files"
roster = json.loads((capsule / "evidence.json").read_bytes())["files"]
externs = []
for name in ("serde", "serde_json"):
    archive, = files.glob(f"lib{name}-*.rlib")
    for path in (archive.with_suffix(".rmeta"), archive):
        with path.open("rb") as stream:
            assert not path.is_symlink() and file_digest(stream, "sha256").hexdigest() == roster[path.name]
        externs.append(f"--extern={name}={path}")


def module(name, path):
    return f'#[path = {json.dumps(str(path), ensure_ascii=False)}] mod {name};\n'


with tempfile.TemporaryDirectory(prefix="pressure-history-", dir=ticket / "🗑️generated") as temporary:
    root = Path(temporary)
    history = root / "warden"
    history.mkdir()
    for row in fixture["slots"]:
        filename = f'{policy["prefix"]}-{row["bucket"]}-{row["slotLevel"]}.json'
        record = {"version": 1, "atMs": row["atMs"], "level": row["level"], "code": "proof",
                  "trigger": "critical" if row["level"] == "danger" else None, "hold": row["level"] != "calm",
                  "host": fixture["host"], "subjects": [{"pid": 42, "kind": "script", "scope": "tree",
                  "start": None, "megabytes": 33, "residentMegabytes": None}], "omittedSubjects": 0,
                  "grants": [], "omittedGrants": 0}
        storage = row["storage"]
        if storage == "unknown-field":
            record["command"] = "private"
        payload = json.dumps(record)
        if storage == "partial":
            payload = payload[:-5]
        if storage == "oversized":
            payload += " " * policy["maximumBytes"]
        if storage == "symlink":
            target = root / "outside-slot.json"
            target.write_text(payload)
            (history / filename).symlink_to(target)
        else:
            (history / filename).write_text(payload)
    (history / "unrelated.json").write_text(json.dumps(record))
    snapshot = snapshot_path.read_text()
    bounded_api = snapshot[snapshot.index("fn open("):snapshot.index("pub fn agrees(")]
    document_limit = next(line for line in snapshot.splitlines() if line.startswith("const MAX_DOCUMENT:"))
    status_source = (status / "🦀️.rs").read_text()
    helpers = status_source[status_source.index("fn integer("):status_source.index("fn protocol(")]
    directory_source = status_source[status_source.index("pub fn warden_directory("):status_source.index("/// 🛡️ Reads the warden publication")]
    harness = root / "probe.rs"
    harness.write_text(
        "use serde_json::{Value,json}; use std::{path::{Path,PathBuf},sync::LazyLock};\n"
        + module("session_store", record_schema) + module("pressure_history", status / "pressure_history.rs")
        + module("arguments", command_status / "arguments.rs")
        + module("catalogues", generator)
        + f'static WARDEN:LazyLock<Value>=LazyLock::new(||serde_json::from_str(include_str!({json.dumps(str(warden), ensure_ascii=False)})).unwrap());\n'
        + helpers + directory_source
        + "mod snapshot {use serde_json::Value; use std::{fs::{self,File},io::Read,path::Path};\n"
        + document_limit + "\n" + bounded_api + "}\n"
        + (ticket / "warden-pressure-history-probe.rs").read_text()
    )
    target_lib = Path(subprocess.check_output([compiler, "--print", "target-libdir"], text=True).strip())
    linker = target_lib.parent / "bin/rust-lld"
    output = root / "probe"
    environment = dict(os.environ, SDKROOT=str(sdk), TMPDIR=temporary, TMP=temporary, TEMP=temporary)
    subprocess.run([compiler, "--edition=2021", "-Zunstable-options", "-Clinker-flavor=darwin-lld",
                    f"-Clinker={linker}", f"-Ldependency={files}", *externs, harness, "-o", output],
                   check=True, env=environment)
    subprocess.run([output, root, "--generate"], cwd=generator_cwd, env=environment,
                   check=True, capture_output=True)
    verbs = (root / "build-verbs.rs").read_text()
    assert '"capacity" => &[' in verbs and 'super::capacity_observation::try_run' in verbs
    print("Authored Rust generator retained the capacity native handler")
    value = json.loads(subprocess.check_output([output, root, str(fixture["nowMs"]),
                                               command_status / "🧪️tests/arguments.json"], env=environment))
    assert [row["atMs"] for row in value["checkpoints"]] == expected, value
    assert value["observedAtMs"] == fixture["nowMs"]
    print(f"SQLite and the exact Rust reader agreed on all {len(fixture['slots'])} retained slots")

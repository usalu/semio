"""🧾 Prove real signals and recoverable output across public export phases."""
from pathlib import Path
import argparse
import hashlib
import json
import os
import select
import signal
import subprocess
import tempfile
import time

ticket = Path(__file__).parent
workspace = next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
generated = ticket / "🗑️generated"
owner = workspace / "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🚦️verbs/📦️export"
fixture = json.loads((owner / "🧪️tests/🔣️.json").read_bytes())
protocol = json.loads((owner / "🧬️schema/🔣️.json").read_bytes())["definitions"]["Protocol"]["const"]
parser = argparse.ArgumentParser()
parser.add_argument("predecessor", type=Path)
parser.add_argument("candidate", type=Path, nargs="?")
args = parser.parse_args()
decoder = json.JSONDecoder()

def command(binary, root, output, language):
    return [binary.resolve(), "--repo", root, "--lang=" + language, "--json", "export", output]

def verify_records(log, previous_count=0, snapshot=None):
    records = log.read_text().splitlines()
    hash_snapshot = hashlib.sha256()
    for sequence, line in enumerate(records, 1):
        record = json.loads(line)
        assert record["sequence"] == sequence
        begin = line.index(',"data":') + len(',"data":')
        _, end = decoder.raw_decode(line, begin)
        data = line[begin:end]
        fields = [record["schema"], str(sequence), record["id"], record["kind"], data]
        assert hashlib.sha256("\0".join(fields).encode()).hexdigest() == record["checksum"], sequence
        if snapshot and sequence > previous_count:
            prefix = "snapshot:" + snapshot + ":"
            assert record["id"].startswith(prefix), record["id"]
            hash_snapshot.update(("\0".join([record["id"][len(prefix):], record["kind"], data])).encode())
    if snapshot:
        assert hash_snapshot.hexdigest() == snapshot
    return len(records)

def interrupt(root, output, case):
    phase = case["phase"]
    checkpoint = case["checkpoint"]
    marker = f"[export.{phase}.{checkpoint}]".encode()
    text = protocol["phases"][phase][checkpoint][case["language"]].encode()
    input_signal = signal.SIGINT
    options = {}
    if os.name == "nt":
        options["creationflags"] = subprocess.CREATE_NEW_PROCESS_GROUP
        input_signal = signal.CTRL_BREAK_EVENT
    deadline = time.monotonic() + 60
    with subprocess.Popen(command(args.candidate, root, output, case["language"]), cwd=root, **options,
                          stdout=subprocess.PIPE, stderr=subprocess.PIPE, bufsize=0) as child:
        got = b""
        while marker + b" " + text not in got:
            assert time.monotonic() < deadline, got[-3000:]
            if os.name == "posix":
                assert select.select([child.stderr], [], [], max(0, deadline - time.monotonic()))[0], got[-3000:]
            data = child.stderr.readline()
            assert data, (child.poll(), got[-3000:])
            got += data
        began = time.monotonic_ns()
        child.send_signal(input_signal)
        stdout, stderr = child.communicate(timeout=10)
        elapsed = (time.monotonic_ns() - began) / 1e6
        got += stderr
        assert child.returncode == case["exit"] and stdout == b"", (child.returncode, stdout[:300], got[-3000:])
        cancelled = protocol["phases"][phase]["cancelled"][case["language"]].encode()
        assert f"[export.{phase}.cancelled]".encode() + b" " + cancelled in got
        if phase == "append":
            assert b"[export.append.staged]" in got and b"(65536/" in got and b"[export.append.committed]" not in got
        return elapsed

with tempfile.TemporaryDirectory(prefix="ex-", dir=generated) as scratch:
    directory = Path(scratch)
    root = directory / "repo"
    (root / ".🧬semio/🦑️repo").mkdir(parents=True)
    (root / "📋️project.json").write_text("{}")
    (root / "package.json").write_text('{"workspaces":[]}')
    (root / "first.rs").write_text("pub fn first() {}\n")
    previous_log = directory / "committed.jsonl"
    reference = subprocess.run(command(args.predecessor, root, previous_log, "en"), cwd=root, check=True, capture_output=True, timeout=30)
    initial = json.loads(reference.stdout)
    count = verify_records(previous_log, snapshot=initial["snapshot"])
    previous = previous_log.read_bytes()
    if not args.candidate:
        assert b"[export.collect.started]" not in reference.stderr
        print("Predecessor does not report a public collection checkpoint.")
        raise SystemExit(0)
    for index in range(5000):
        folder = root / "sources" / f"part-{index // 50:03d}"
        folder.mkdir(parents=True, exist_ok=True)
        (folder / f"subject-{index:05d}.rs").write_text(f"pub fn run_subject_{index:05d}() {{}}\n")
    samples = []
    for case in fixture["cases"]:
        output = directory / (case["phase"] + ".jsonl")
        output.write_bytes(previous)
        elapsed = interrupt(root, output, case)
        assert (output.read_bytes() == previous) == case["unchanged"], case
        assert not output.with_suffix(".jsonl.stage").exists() and not output.with_suffix(".jsonl.stage.next").exists(), case
        samples.append({**case, "signalToExitMs": elapsed})
    retry = directory / "append.jsonl"
    result = subprocess.run(command(args.candidate, root, retry, "de"), cwd=root, check=True, capture_output=True, timeout=60)
    assert b"[export.append.committed]" in result.stderr
    document = json.loads(result.stdout)
    total = verify_records(retry, previous_count=count, snapshot=document["snapshot"])
    assert retry.read_bytes().startswith(previous) and total > count
    restored = directory / "reference.jsonl"
    restored.write_bytes(previous)
    old = subprocess.run(command(args.predecessor, root, restored, "en"), cwd=root, check=True, capture_output=True, timeout=90)
    assert json.loads(old.stdout)["snapshot"] == document["snapshot"] and restored.read_bytes() == retry.read_bytes()
    report = {"candidate": str(args.candidate.resolve()), "cases": samples, "prefixEvents": count, "retryEvents": total,
              "snapshot": document["snapshot"], "logSha256": hashlib.sha256(retry.read_bytes()).hexdigest()}
    (generated / "routes/export-interrupt.json").write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
    print(json.dumps(report, ensure_ascii=False))

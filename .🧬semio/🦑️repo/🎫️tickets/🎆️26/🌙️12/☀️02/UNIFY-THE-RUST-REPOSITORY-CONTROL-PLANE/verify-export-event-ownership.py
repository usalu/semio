"""🔒 Verify public cancellation while another process exclusively owns the export log."""
import hashlib
import json
import os
from pathlib import Path
import queue
import signal
import subprocess
import sys
import tempfile
import threading
import time

cli, actor, scratch = map(Path, sys.argv[1:])
protocol = next(parent for parent in Path(__file__).parents if (parent / "Cargo.toml").is_file()) / (
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🚦️verbs/📦️export/🧬️schema/🔣️.json"
)
texts = json.loads(protocol.read_bytes())["definitions"]["Protocol"]["const"]["phases"]["append"]
decoder = json.JSONDecoder()


def export(root, log, language):
    return [cli, "--repo", root, "--lang=" + language, "--json", "export", log]


def run(root, log, language):
    return subprocess.run(export(root, log, language), cwd=root, capture_output=True, check=True, timeout=15)


def check_records(log):
    ids = []
    for index, row in enumerate(log.read_text().splitlines(), 1):
        item = json.loads(row)
        assert item["sequence"] == index
        ids.append(item["id"])
        begin = row.index(',"data":') + len(',"data":')
        _, end = decoder.raw_decode(row, begin)
        fields = [item["schema"], str(index), item["id"], item["kind"], row[begin:end]]
        assert hashlib.sha256("\0".join(fields).encode()).hexdigest() == item["checksum"]
    assert ids
    return ids


def wait_for(stream, expected, limit=15):
    result = queue.Queue()

    def scan():
        for line in stream:
            if expected in line:
                result.put(True)
                return
        result.put(False)

    threading.Thread(target=scan, daemon=True).start()
    assert result.get(timeout=limit), expected


def prove(root, log, language):
    run(root, log, language)
    old = log.read_bytes()
    ids = check_records(log)
    (root / f"changed-{language}.rs").write_text(f"fn changed_{language}() {{}}\n")
    stage = log.with_name(log.name + ".stage")
    lock = log.with_name(log.name + ".lock")
    identity = lock.stat()
    with subprocess.Popen([actor, "append", log, "holder-" + language, "131072", "staged"],
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as writer:
        try:
            wait_for(writer.stdout, b"phase staged")
            stage_bytes = stage.read_bytes()
            flags = subprocess.CREATE_NEW_PROCESS_GROUP if os.name == "nt" else 0
            with subprocess.Popen(export(root, log, language), cwd=root, stdout=subprocess.PIPE,
                                  stderr=subprocess.PIPE, creationflags=flags) as waiting:
                try:
                    wait_for(waiting.stderr, b"[export.append.waiting] " + texts["waiting"][language].encode())
                    began = time.monotonic_ns()
                    waiting.send_signal(signal.CTRL_BREAK_EVENT if os.name == "nt" else signal.SIGINT)
                    stdout, stderr = waiting.communicate(timeout=10)
                    latency = (time.monotonic_ns() - began) / 1e6
                    assert (waiting.returncode, stdout) == (130, b""), (waiting.returncode, stdout, stderr)
                    assert texts["cancelled"][language].encode() in stderr
                finally:
                    if waiting.poll() is None:
                        waiting.kill()
            assert stage.read_bytes() == stage_bytes and log.read_bytes() == old
            out, err = writer.communicate(b"continue\n", timeout=10)
            assert writer.returncode == 0 and b"ok holder-" + language.encode() in out, err
        finally:
            if writer.poll() is None:
                writer.kill()
    assert check_records(log) == ids + ["holder-" + language]
    run(root, log, language)
    assert os.path.samestat(identity, lock.stat())
    assert len(check_records(log)) > len(ids) + 1 and not stage.exists()
    return latency


with tempfile.TemporaryDirectory(prefix="ep-", dir=scratch) as name:
    folder = Path(name)
    measurements = {}
    for language in ("en", "de"):
        root = folder / language
        (root / ".🧬semio/🦑️repo").mkdir(parents=True)
        (root / "📋️project.json").write_text("{}")
        (root / "package.json").write_text('{"workspaces":[]}')
        (root / "first.rs").write_text("fn first() {}\n")
        measurements[language] = prove(root, folder / (language + ".jsonl"), language)
    print(json.dumps({"signalToExitMs": measurements, "candidate": str(cli)}))

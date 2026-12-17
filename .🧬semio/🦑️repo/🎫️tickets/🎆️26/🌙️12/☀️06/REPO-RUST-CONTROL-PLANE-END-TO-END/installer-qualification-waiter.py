"""🔒 Qualifies one frozen producer using its terminal archive witness."""

import argparse
import hashlib
import json
from pathlib import Path
import re
import runpy
import subprocess
import sys
import time


TICKET = Path(__file__).resolve().parent
RUN_ID = re.compile(r"[0-9]{8}T[0-9]{9}Z-[0-9]+-[a-z0-9]+")
DIGEST = re.compile(r"[0-9a-f]{64}")
TERMINAL = {"finished", "failed", "cancelled", "abandoned"}


def physical(path, directory=False):
    if not path.is_absolute() or path.resolve(strict=True) != path:
        raise ValueError(f"Physical path required: {path}")
    if not (path.is_dir() if directory else path.is_file()):
        raise ValueError(f"Unexpected path type: {path}")
    return path


def identity(producer, witness, source):
    if producer == witness or not RUN_ID.fullmatch(producer) or not RUN_ID.fullmatch(witness) or not DIGEST.fullmatch(source):
        raise ValueError("Distinct exact producer and witness runs and a frozen source digest are required")


def ready(path, run, producer_is_alive):
    record = json.loads(physical(path / "run.json").read_bytes())
    if record.get("id") != run:
        raise ValueError(f"Run identity mismatch: {run}")
    state = record.get("state")
    if state in TERMINAL:
        if state != "finished" or type(record.get("exitCode")) is not int or record["exitCode"] != 0:
            raise ValueError(f"Unsuccessful terminal run {run} ({state}, exit {record.get('exitCode')})")
        return True
    pid = record.get("pid")
    if state != "running" or type(pid) is not int or not producer_is_alive(pid):
        raise ValueError(f"Run is not live: {run}")
    return False


def receipt(log, kind):
    selected = None
    with physical(log).open(encoding="utf-8", errors="replace") as stream:
        for line in stream:
            if line.startswith('{"kind":'):
                row = json.loads(line)
                if row.get("kind") == kind:
                    if selected is not None:
                        raise ValueError(f"Duplicate {kind} record")
                    selected = row
    if selected is None:
        raise ValueError(f"Missing {kind} record")
    return selected


def record_bytes(path, expected):
    if not isinstance(expected, str) or not DIGEST.fullmatch(expected):
        raise ValueError("Exact SHA-256 evidence required")
    with physical(path).open("rb") as stream:
        raw = stream.read(1024 * 1024 + 1)
    if len(raw) > 1024 * 1024 or hashlib.sha256(raw).hexdigest() != expected:
        raise ValueError(f"Invalid evidence bytes: {path}")
    return json.loads(raw)


def authenticate(generated, producer, witness, source):
    custody = receipt(witness / "output.log", "private-install-archive-custody")
    if custody.get("producer") != producer.name or custody.get("source") != source:
        raise ValueError("Archive custody identity mismatch")
    archive = physical(Path(custody["root"]), directory=True)
    if archive.parent != generated or not archive.name.startswith("ia-"):
        raise ValueError("Ticket-owned installer archive required")
    digest = custody["sha256"]
    persisted = record_bytes(archive / "evidence.json", digest)
    if persisted.get("version") != 1 or persisted.get("producer") != producer.name or persisted.get("sourceDigest") != source:
        raise ValueError("Archive evidence identity mismatch")
    handoff = receipt(producer / "output.log", "semio-private-frozen-release")
    release = physical(Path(handoff["receipt"]["path"]))
    if not release.is_relative_to(generated):
        raise ValueError("Ticket-owned release receipt required")
    expected = handoff["receipt"]["sha256"]
    if record_bytes(release, expected).get("source") != source:
        raise ValueError("Release receipt source mismatch")
    return physical(archive / "files", directory=True), digest, expected


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--producer-run", required=True)
    parser.add_argument("--source-digest", required=True)
    parser.add_argument("--witness-run", required=True)
    parser.add_argument("--sdk", type=Path, required=True)
    parser.add_argument("--language", choices=("en", "de"), required=True)
    args = parser.parse_args()
    identity(args.producer_run, args.witness_run, args.source_digest)
    sdk = physical(args.sdk, directory=True)
    runs = Path.cwd().resolve() / ".cache/f/runs"
    producer, witness = (physical(runs / key, directory=True) for key in (args.producer_run, args.witness_run))
    generated = physical(TICKET / "🗑️generated", directory=True)
    sys.dont_write_bytecode = True
    held = runpy.run_path(str(TICKET / "held-public-qualification.py"))
    deadline = time.monotonic() + 21600
    while True:
        producer_ready = ready(producer, args.producer_run, held["producer_is_alive"])
        witness_ready = ready(witness, args.witness_run, held["producer_is_alive"])
        if producer_ready and witness_ready:
            break
        if time.monotonic() >= deadline:
            raise TimeoutError("Installer qualification evidence deadline expired")
        print(f"Waiting for producer {args.producer_run} and witness {args.witness_run}", flush=True)
        time.sleep(30)
    archive, digest, expected = authenticate(generated, producer, witness, args.source_digest)
    candidate, _ = held["qualification"](producer / "output.log", frozen=True)
    language = "--language=" + args.language
    result = subprocess.run(
        ["repo", "capacity", "run", "--memory=768", "--jobs=1", language, "--",
         sys.executable, "-B", TICKET / "private-frozen-install-proof.py", archive,
         "--prepare-driver", "--expected-source", args.source_digest, "--producer-run", args.producer_run,
         "--expected-receipt", expected, "--archive-evidence-sha256", digest, "--link-sdk", sdk, language],
        stdout=subprocess.PIPE, text=True, check=True,
    )
    print(result.stdout, end="", flush=True)
    drivers = [path for line in result.stdout.splitlines() if line
               for path in (Path(line),) if path.parent.parent == generated and path.parent.name.startswith("install-")]
    if len(drivers) != 1 or drivers[0].name != "tests":
        raise ValueError("One exact prepared ticket driver required")
    driver = physical(drivers[0])
    subprocess.run(
        ["repo", "tools", "exec", "--tool=semio", "--light", language, "bun", "--",
         TICKET / "private-frozen-install.ts", "--bundle", candidate.parent, driver, "--trace", language],
        check=True,
    )
    print(f"Private installer qualification passed for {args.producer_run}", flush=True)


if __name__ == "__main__":
    main()

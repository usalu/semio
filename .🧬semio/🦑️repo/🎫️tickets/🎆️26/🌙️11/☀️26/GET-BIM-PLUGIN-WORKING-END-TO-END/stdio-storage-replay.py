import hashlib
import json
import os
import re
from pathlib import Path
import sqlite3
import subprocess
import sys
import time

from stdio_replay_lock import acquire

TICKET = Path(__file__).resolve().parent
PREDECESSOR = "20261210T054316062Z-95602-ummi8c"
GENERATION = "930c282d1a286bdead9e57319a3ffd5a28a53ef27f327cf4ff11d90b6d5e411f"
EXECUTABLE_SHA256 = "c933ab3a5b7e6af8c5c8eb7294f6a47e73d7a90999b3868ec33a49edf378c950"
INSTALLATION = Path.home() / ".local/share/semio/repo"
BINARY = INSTALLATION / "g" / GENERATION / "repo"
RUST = Path(".cache/b/r/m")
WARDEN = Path.home() / "Library/Caches/semio/host-capacity/warden"
GIB = 1024**3
ROUTE_ROOT = "🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🏠️bim/🧪️tests"
ROUTES = [f"{ROUTE_ROOT}/{case}/🦀️.rs" for case in ("🗂️registered-surfaces", "🏗️ifc-round-trip")]
KEYS = ("sameMount", "fresh", "hostAboveFloor", "imageRecovered", "memoryNormal", "memoryAdmitted")
ENV = {**os.environ, "SEMIO_REPO_SELF_REINSTALL": "off"}


def emit(**event):
    print(json.dumps(event, ensure_ascii=False), flush=True)


def document(path):
    return json.loads(path.read_bytes())


def gate(facts):
    return all(facts[key] is True for key in KEYS)


def verify_vectors():
    vectors = document(TICKET / "stdio-replay-gate.vectors.json")
    with sqlite3.connect(":memory:") as oracle:
        oracle.execute("CREATE TABLE observation (sameMount, fresh, hostAboveFloor, imageRecovered, memoryNormal, memoryAdmitted)")
        for row in vectors:
            oracle.execute("DELETE FROM observation")
            oracle.execute("INSERT INTO observation VALUES (?, ?, ?, ?, ?, ?)", tuple(row[key] for key in KEYS))
            value, = oracle.execute(
                "SELECT coalesce(min(sameMount,fresh,hostAboveFloor,imageRecovered,memoryNormal,memoryAdmitted),0) = 1 FROM observation"
            ).fetchone()
            if gate(row) != row["expected"] or bool(value) != row["expected"]:
                raise RuntimeError(f"Replay admission vector differs: {row['name']}")
    emit(state="verified-replay-gate-vectors", count=len(vectors))


def free_bytes(path):
    volume = os.statvfs(path)
    return volume.f_bavail * volume.f_frsize


def measure():
    disk = document(WARDEN / "disk-watermark.json")
    memory = document(WARDEN / "state.json")
    rust = next(image for image in disk["images"] if image["id"] == "rust")
    now = time.time() * 1000
    rust_free = free_bytes(RUST)
    host_free = free_bytes(Path("."))
    host_floor = disk["thresholds"]["hardBytes"] + disk.get("floor", {}).get("lookaheadBytes", 0)
    headroom = memory["headroomMegabytes"]
    return dict(
        sameMount=RUST.is_mount() and RUST.stat().st_dev != Path(".").stat().st_dev,
        fresh=0 <= now - disk["atMs"] <= 60_000 and 0 <= now - memory["atMs"] <= 60_000,
        hostAboveFloor=disk["level"] != "hard" and min(host_free, disk["volume"]["freeBytes"]) >= host_floor,
        imageRecovered=rust["level"] != "hard" and min(rust_free, rust["freeBytes"]) >= 8 * GIB,
        memoryNormal=memory["host"]["pressure"] == "normal" and memory["host"]["swapOutMegabytesPerSecond"] == 0,
        memoryAdmitted=headroom >= 1403,
        rustFreeBytes=rust_free, hostFreeBytes=host_free,
        hostFloorBytes=host_floor, headroomMegabytes=headroom,
    )


def predecessor_verified():
    path = Path(".cache/f/runs") / PREDECESSOR
    run = document(path / "run.json")
    if run["id"] != PREDECESSOR or run["state"] != "failed" or run["exitCode"] != 143 or run["signal"] != 15:
        raise RuntimeError("Predecessor is missing the exact guarded stop verdict.")
    with (path / "output.log").open(encoding="utf-8", errors="replace") as log:
        launches, exits, storage_errors = [], [], 0
        for line in log:
            if line.startswith('{"state": "starting-registered-replay"'):
                launches.append(json.loads(line)["route"])
            elif line.startswith('{"state": "registered-route-exit"'):
                item = json.loads(line)
                exits.append((item["route"], item["status"]))
            elif line.startswith("error:") and "No space left on device" in line and "/p4b767/" in line:
                storage_errors += 1
    if launches != ROUTES[:1] or exits != [(ROUTES[0], 1)] or storage_errors != 2:
        raise RuntimeError("Predecessor events differ from the verified two storage failures and one route exit.")


def executable_verified():
    installed = document(INSTALLATION / "current.json")["generation"]
    with BINARY.open("rb") as binary:
        digest = hashlib.file_digest(binary, "sha256").hexdigest()
    pair = document(BINARY.parent / "pair.json")
    release = document(BINARY.parent / "release-source.json")
    binary = release["binary"]
    if (
        installed != GENERATION
        or document(INSTALLATION / "current.json")["generation"] != GENERATION
        or digest != EXECUTABLE_SHA256
        or pair["frontend"] != digest
        or binary != {"name": "repo", "sha256": digest, "bytes": BINARY.stat().st_size}
        or release["source"] != "a03d5cca404b7c86af192924a667cd3dc1931031d507161381635b8a40d0eae3"
    ):
        raise RuntimeError("Installed repo identity changed.")


def await_recovery():
    deadline = time.monotonic() + 5400
    previous = None
    consecutive = 0
    while time.monotonic() < deadline:
        try:
            facts = measure()
            blocked = tuple(key for key in KEYS if not facts[key])
        except (OSError, ValueError, KeyError, StopIteration, TypeError) as error:
            facts, blocked = {}, (type(error).__name__,)
        if blocked != previous:
            emit(state="registered-disk-recovery", blocked=blocked, **facts)
            previous = blocked
        if facts and gate(facts):
            consecutive += 1
            if consecutive == 2:
                return
        else:
            consecutive = 0
        time.sleep(20)
    sys.exit(3)


def run_routes(routes, binary, verify, predecessor, *, alone=False):
    binary = verify() or binary
    lock = TICKET / "🗑️generated" / "stdio-storage-replay.owner"
    with acquire(lock, {"pid": os.getpid(), "predecessor": predecessor}):
        for route in routes:
            while True:
                await_recovery()
                binary = verify() or binary
                status = json.loads(subprocess.check_output([str(binary), "capacity", "status", "--json"], env=ENV, timeout=30))
                busy = alone and any(
                    grant["operation"] not in {"maintenance", "interactive-service"}
                    for grant in status["grants"]
                )
                if not busy and status["evaluation"]["headroomMegabytes"] >= 1403 and gate(measure()):
                    break
                time.sleep(20)
            binary = verify() or binary
            emit(state="starting-registered-replay", route=route)
            result = subprocess.run([str(binary), "test-file", "--json", "--", route], env=ENV, check=False)
            emit(state="registered-route-exit", route=route, status=result.returncode)
            if result.returncode:
                sys.exit(1)


def replay():
    predecessor_verified()
    run_routes(ROUTES, BINARY, executable_verified, PREDECESSOR)


def continuation_boundary(run, launches, exits):
    return (
        run.get("state") == "failed"
        and run.get("exitCode") == 1
        and launches == ROUTES[:1]
        and exits == [(ROUTES[0], 0)]
    )


def storage_error(line):
    return line.startswith("rustc-LLVM ERROR: IO failure on output stream: No space left on device") or bool(re.fullmatch(
        r"error: failed to build archive at `[^\n`]*[/\\]libsemio_hub_stdio_bim-7d27824a828ce666\.rlib`: No space left on device \(os error 28\)",
        line.rstrip("\r\n"),
    ))


def verify_storage_error_vectors():
    vectors = document(TICKET / "stdio-storage-error.vectors.json")
    with sqlite3.connect(":memory:") as oracle:
        for line, expected in vectors:
            value, = oracle.execute(
                "SELECT (? LIKE 'rustc-LLVM ERROR: IO failure on output stream: No space left on device%') OR (? GLOB 'error: failed to build archive at `*/libsemio_hub_stdio_bim-7d27824a828ce666.rlib`: No space left on device (os error 28)')",
                (line, line),
            ).fetchone()
            if storage_error(line) != expected or bool(value) != expected:
                raise RuntimeError("Storage error vector differs")
    emit(state="verified-storage-error-vectors", count=len(vectors))


def retry_boundary(run, launches, exits, storage_refusal):
    return (
        run.get("state") == "failed"
        and run.get("exitCode") == 1
        and launches == ROUTES[:1]
        and exits == [(ROUTES[0], 1)]
        and storage_refusal
    )


def resume(previous, release_source, source_root, *, retry):

    if not re.fullmatch(r"[0-9]{8}T[0-9]{9}Z-[0-9]+-[a-z0-9]+", previous):
        raise SystemExit("Invalid Stdio replay run ID.")
    directory = Path(".cache/f/runs") / previous
    run = document(directory / "run.json")
    launches, exits = [], []
    llvm_full = recovery_refused = False
    with (directory / "output.log").open(encoding="utf-8", errors="replace") as log:
        for line in log:
            if line.startswith('{"state": "starting-registered-replay"'):
                launches.append(json.loads(line)["route"])
            elif line.startswith('{"state": "registered-route-exit"'):
                result = json.loads(line)
                exits.append((result["route"], result["status"]))
            elif storage_error(line):
                llvm_full = True
            elif line.startswith("[repo cargo] not retrying: selected target volume has "):
                recovery_refused = True
    allowed = (
        retry_boundary(run, launches, exits, llvm_full and recovery_refused)
        if retry else continuation_boundary(run, launches, exits)
    )
    if run["id"] != previous or not allowed:
        raise SystemExit("Previous Stdio receipts do not permit the requested route replay.")

    proof = json.loads(subprocess.check_output(
        [sys.executable, str(TICKET / "bim-worker-installed-check.py"), release_source, source_root, GENERATION],
        env=ENV, timeout=90,
    ))
    binary = Path(proof["binary"])
    verified_binary = binary.stat()
    expected_sha = proof["sha256"]

    def verify():
        nonlocal binary, proof, verified_binary
        pointer = INSTALLATION / "current.json"
        previous_generation = proof["generation"]
        generation = document(pointer)["generation"]
        if generation != previous_generation:
            if not re.fullmatch(r"[0-9a-f]{64}", generation):
                raise RuntimeError("Invalid replacement generation.")
            receipt = document(INSTALLATION / "g" / generation / "release-source.json")
            if receipt["binary"]["sha256"] != expected_sha:
                raise RuntimeError("The replacement frontend binary digest changed.")
            source = receipt["source"]
            if not re.fullmatch(r"[0-9a-f]{64}", source):
                raise RuntimeError("Invalid replacement source.")
            candidate = json.loads(subprocess.check_output(
                [sys.executable, str(TICKET / "bim-worker-installed-check.py"), source,
                 str(Path(source_root).parent / source[:12]), proof["generation"]],
                env=ENV, timeout=90,
            ))
            if not rollover_allowed(candidate.get("generation") == generation, candidate.get("state") == "ready", candidate.get("sha256") == expected_sha):
                raise RuntimeError("Replacement frontend was not verified with identical bytes.")
            binary = Path(candidate["binary"])
            verified_binary = binary.stat()
            proof = candidate
        current = binary.stat()
        if (document(pointer)["generation"] != proof["generation"]
            or (current.st_dev, current.st_ino, current.st_size, current.st_mtime_ns, current.st_ctime_ns)
            != (verified_binary.st_dev, verified_binary.st_ino, verified_binary.st_size, verified_binary.st_mtime_ns, verified_binary.st_ctime_ns)):
            raise RuntimeError("The replacement frontend changed during IFC continuation.")
        if generation != previous_generation:
            emit(state="verified-identical-frontend-rollover", generation=generation, sha256=expected_sha, source=source)
        return binary

    run_routes(ROUTES if retry else ROUTES[1:], binary, verify, previous, alone=retry)


def verify_continuation_vectors():
    vectors = document(TICKET / "stdio-continuation.vectors.json")
    with sqlite3.connect(":memory:") as oracle:
        for row in vectors:
            value, = oracle.execute(
                "SELECT coalesce(? = 'failed' AND ? = 1 AND json(?) = '[0]' AND json(?) = '[[0,0]]', 0)",
                (row["state"], row["exitCode"], json.dumps(row["launches"]), json.dumps(row["exits"])),
            ).fetchone()
            launches = [ROUTES[index] for index in row["launches"]]
            exits = [(ROUTES[index], status) for index, status in row["exits"]]
            if continuation_boundary(row, launches, exits) != row["expected"] or bool(value) != row["expected"]:
                raise RuntimeError(f"Stdio continuation vector differs: {row['name']}")
            has_storage_refusal = row["storageRefusal"]
            retry_value, = oracle.execute(
                "SELECT coalesce(? = 'failed' AND ? = 1 AND json(?) = '[0]' AND json(?) = '[[0,1]]' AND ?, 0)",
                (row["state"], row["exitCode"], json.dumps(row["launches"]), json.dumps(row["exits"]), has_storage_refusal),
            ).fetchone()
            if retry_boundary(row, launches, exits, has_storage_refusal) != row["retry"] or bool(retry_value) != row["retry"]:
                raise RuntimeError(f"Stdio storage retry vector differs: {row['name']}")
    emit(state="verified-stdio-continuation-vectors", count=len(vectors))


def rollover_allowed(current, verified, same_bytes):
    return bool(current and verified and same_bytes)


def verify_rollover_vectors():
    vectors = document(TICKET / "stdio-launcher-rollover.vectors.json")
    with sqlite3.connect(":memory:") as oracle:
        for row in vectors:
            actual, = oracle.execute("SELECT ? AND ? AND ?", (row["current"], row["verified"], row["sameBytes"])).fetchone()
            if rollover_allowed(row["current"], row["verified"], row["sameBytes"]) != bool(row["expected"]) or bool(actual) != bool(row["expected"]):
                raise RuntimeError(f"Rollover vector differs: {row['scenario']}")
    emit(state="verified-launcher-rollover-vectors", count=len(vectors))


def main():
    verify_vectors()
    verify_continuation_vectors()
    verify_rollover_vectors()
    verify_storage_error_vectors()
    if sys.argv[1:] == ["--watch"]:
        replay()
    elif len(sys.argv) == 5 and sys.argv[1] in {"--resume-ifc", "--retry-storage"}:
        resume(*sys.argv[2:], retry=sys.argv[1] == "--retry-storage")
    elif sys.argv[1:]:
        sys.exit(2)


if __name__ == "__main__":
    main()

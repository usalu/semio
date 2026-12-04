"""⏳️ Defer current-source Stdio CAD descriptor proof until priority owners end."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import time
from watch_priority_owners import alive, owners, parse_watch_args

TICKET = Path(__file__).resolve().parent
ROOT = TICKET.parents[6]
GENERATED = TICKET / "🗑️generated"
WAIT_SECONDS = 28800
CARGO_SECONDS = 21600
SOURCES = ["🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🛠️cad/🦀️.rs", "🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🛠️cad/🧩️component/🔣️.json", "🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🛠️cad/🧩️component/🛂️.descriptor.semio", "🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🛠️cad/🧪️tests/🗂️registered-surfaces/🦀️.rs"]

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def snapshot_witness(log):
    with log.open(encoding="utf-8", errors="replace") as stream:
        text = stream.read(65536)
    match = re.search(r"Source snapshot (sha256:[a-f0-9]{12,64})\b", text)
    if match is None:
        return None
    prefix = match[1]
    candidates = []
    for path in (Path.home() / ".l").glob("*/s/*.receipt.json"):
        try:
            raw = path.read_bytes()
            row = json.loads(raw)
            full = row.get("digest", "")
            frozen = Path(row.get("snapshotRoot", ""))
            if row.get("consistent") is not True or not re.fullmatch(r"sha256:[a-f0-9]{64}", full) or not full.startswith(prefix) or Path(row.get("liveRoot", "")).resolve() != ROOT.resolve() or not all((frozen / item).is_file() for item in SOURCES):
                continue
            candidates.append({"snapshot":full,"snapshotReceiptSha256":hashlib.sha256(raw).hexdigest(),"sources":{item:digest(frozen / item) for item in SOURCES},"descriptorJson":json.loads((frozen / SOURCES[1]).read_text(encoding="utf-8"))})
        except (OSError, ValueError, TypeError):
            continue
    if len({item["snapshot"] for item in candidates}) != 1:
        return None
    return candidates[0]

def execute(name, args, environment, output):
    log = output / (name + ".log")
    with log.open("x", encoding="utf-8") as stream:
        print("Command: " + json.dumps(args, ensure_ascii=False), file=stream, flush=True)
        child = subprocess.Popen(args, cwd=ROOT, env={**environment,"SEMIO_TICKET_DIR":str(TICKET)}, stdout=stream, stderr=subprocess.STDOUT)
        deadline = time.monotonic() + CARGO_SECONDS
        witness = None
        while child.poll() is None and time.monotonic() < deadline:
            if witness is None:
                witness = snapshot_witness(log)
            time.sleep(2)
        if child.poll() is None:
            child.terminate()
            try:
                child.wait(timeout=30)
            except subprocess.TimeoutExpired:
                child.kill()
                child.wait()
            print("Cargo proof timed out", file=stream, flush=True)
            return 124, witness
        if witness is None:
            witness = snapshot_witness(log)
        print(f"Cargo proof exit {child.returncode}", file=stream, flush=True)
    return child.returncode, witness

def native_cargo():
    """🦀 Select the ordinary repository-owned native Stdio test ingress."""
    return ["repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1", "--", "test", "--manifest-path", str(ROOT / "🌎️hub/Cargo.toml")]

def run_registration(cargo, env, output):
    """🧾 Prove all three named registration laws against one observed snapshot."""
    code, registration = execute("registration", cargo + ["-p", "semio-hub-stdio-cad", "--test", "registered_surfaces"], env, output)
    if registration is not None:
        registration.pop("descriptorJson")
        (output / "registration-source.json").write_text(json.dumps(registration, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    names = ["the_assembly_registers_the_apps_of_the_committed_descriptor", "every_registered_dialect_has_exactly_one_editor_and_one_viewer", "the_hosted_kinds_and_activations_match_the_committed_descriptor"]
    with (output / "registration.log").open(encoding="utf-8", errors="replace") as stream:
        passed = {name for line in stream for name in names if f"test {name} ... ok" in line}
    ok = code == 0 and registration is not None and len(passed) == len(names)
    print("Registration suite exit %s; exact three laws %s" % (code, "passed" if ok else "not established"), flush=True)
    return 0 if ok else code or 2

def main():
    args = parse_watch_args()
    priority = owners(args)
    output = GENERATED / ("stdio-cad-current-native-proof-" + args.label)
    print(f"Deferred Stdio CAD proof owner PID {os.getpid()}; waiting on {priority}", flush=True)
    deadline = time.monotonic() + WAIT_SECONDS
    pending = dict(priority)
    while pending and time.monotonic() < deadline:
        for name, pid in list(pending.items()):
            if not alive(pid):
                print(f"Priority {name} PID {pid} ended", flush=True)
                del pending[name]
        if pending:
            time.sleep(10)
    if pending:
        print(f"SKIPPED: priority owners still alive at bound: {pending}", flush=True)
        return 124
    output.mkdir(exist_ok=False)
    emitted = output / "emitted"
    emitted.mkdir()
    env = {**os.environ, "SEMIO_LANGUAGE":"en", "SEMIO_DESCRIBE_EMIT_DIR":str(emitted)}
    cargo = native_cargo()
    print("Priority owners ended; starting one locally admitted descriptor test", flush=True)
    code, witness = execute("descriptor", cargo + ["-p", "semio-hub-stdio-cad-component", "--lib", "descriptor_is_fresh", "--", "--exact"], env, output)
    source_json = None if witness is None else witness.pop("descriptorJson")
    if witness is not None:
        (output / "descriptor-source.json").write_text(json.dumps(witness, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    pair = emitted / "stdio-cad"
    pack, descriptor = pair / "🛂️.descriptor.semio", pair / "🔣️.json"
    with (output / "descriptor.log").open(encoding="utf-8", errors="replace") as stream:
        descriptor_passed = any("test descriptor_is_fresh ... ok" in line for line in stream)
    if code != 0 or witness is None or not descriptor_passed or not pack.is_file() or not descriptor.is_file():
        print(f"Descriptor proof did not pass or source/emission was not retained (exit {code})", flush=True)
        return code or 2
    if digest(pack) != witness["sources"][SOURCES[2]] or json.loads(descriptor.read_text(encoding="utf-8")) != source_json:
        print("Descriptor pair differs from the frozen source", flush=True)
        return 2
    proof = {"version":1, "snapshot":witness["snapshot"], "snapshotReceiptSha256":witness["snapshotReceiptSha256"], "descriptorPackSha256":digest(pack), "descriptorJsonSha256":digest(descriptor), "descriptor":"pass"}
    (output / "descriptor-proof.json").write_text(json.dumps(proof, indent=2) + "\n", encoding="utf-8")
    print("Descriptor passed for %s; running the registration suite" % witness["snapshot"], flush=True)
    return run_registration(cargo, env, output)


if __name__ == "__main__":
    raise SystemExit(main())

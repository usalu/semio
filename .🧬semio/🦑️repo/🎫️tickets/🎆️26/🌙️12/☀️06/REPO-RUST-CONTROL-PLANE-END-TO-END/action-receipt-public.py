"""🧾 Qualify public native receipt output using one signed release and an existing Products action."""
from argparse import ArgumentParser
from hashlib import sha256
from importlib.util import module_from_spec, spec_from_file_location
from pathlib import Path
import json
import os
import re
import stat
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True
TICKET = Path(__file__).parent.resolve()
loader = spec_from_file_location("public_receipt", TICKET / "held-public-qualification.py")
public_receipt = module_from_spec(loader)
loader.loader.exec_module(public_receipt)
ROOT = Path.cwd().resolve()
LIBRARY = ROOT / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
STORAGE = ROOT / "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage"
KEY = "4db45b6bd796865042b04c91cefef21fc9dfa0dd80f8e6db2b31dceeac51040a"
TASK = "@semio-tech/repo-launcher-go:test:prototype"
ZERO = "0" * 64
MARKER = "cache.tasks.native-served"
Q4 = (
    "20261216T085558709Z-56934-nyxp8y",
    "39c037a69e1d2031c562e82861fa7822e1ea33e7b670f9a96d95bbc63c54b0c8",
    "f3333d246d9e0fd4105f9ac945615152293b562497516adbb6e1200dee8380d6",
)

def require(condition, message):
    if not condition:
        raise ValueError(message)

def stamp(facts):
    return (facts.st_dev, facts.st_ino, facts.st_size, facts.st_mode,
            facts.st_nlink, facts.st_mtime_ns, facts.st_ctime_ns)

def physical(path, maximum, single=True):
    require(path.resolve(strict=True) == path, f"physical path required for {path.name}")
    before = path.lstat()
    require(stat.S_ISREG(before.st_mode) and before.st_size <= maximum
            and (not single or before.st_nlink == 1), f"unexpected physical file {path.name}")
    with os.fdopen(os.open(path, os.O_RDONLY | getattr(os, "O_NOFOLLOW", 0) |
                        getattr(os, "O_NONBLOCK", 0) | getattr(os, "O_BINARY", 0)), "rb") as stream:
        require(stamp(os.fstat(stream.fileno())) == stamp(before), f"open identity changed for {path.name}")
        raw = stream.read(before.st_size + 1)
        require(len(raw) == before.st_size and stamp(os.fstat(stream.fileno())) == stamp(before)
                and stamp(path.lstat()) == stamp(before), f"read identity changed for {path.name}")
    return raw, stamp(before)

def authenticated_release(args):
    require(re.fullmatch(r"[0-9]{8}T[0-9]{9}Z-[0-9]+-[a-z0-9]+", args.producer), "invalid producer")
    require(all(re.fullmatch(r"[0-9a-f]{64}", digest) for digest in (args.source, args.receipt)), "invalid digest")
    directory = ROOT / ".cache/f/runs" / args.producer
    run = json.loads(physical(directory / "run.json", 1048576, single=False)[0])
    require((run.get("id"), run.get("state"), run.get("exitCode")) == (args.producer, "finished", 0),
            "exact producer is not terminal successful")
    log = directory / "output.log"
    raw, _ = physical(log, 64 * 1048576, single=False)
    prefix = b'{"kind":"semio-private-frozen-release",'
    rows = [json.loads(line) for line in raw.splitlines() if line.startswith(prefix)]
    require(len(rows) == 1, "unique private release receipt expected")
    row = rows[0]
    binary, digest = public_receipt.qualification(log, frozen=True)
    require(digest == row["frontend"]["digest"] and Path(row["destination"]) == binary.parent,
            "private executable disagrees with producer evidence")
    release = binary.with_name("release-source.json")
    require(row["receipt"]["path"] == str(release) and row["receipt"]["sha256"] == args.receipt,
            "release source receipt disagrees with supplied digest")
    signed, signed_stamp = physical(release, 1048576)
    require(sha256(signed).hexdigest() == args.receipt, "physical release source receipt hash mismatch")
    receipt = json.loads(signed)
    require((receipt["version"], receipt["source"]) == (1, args.source), "wrong frozen source")
    for subject, report_name in (("binary", "frontend"), ("dispatcher", "dispatcher")):
        expected = receipt[subject]
        path = binary.with_name(expected["name"])
        report = row[report_name]
        require((report["path"], report["digest"], report["bytes"]) ==
                (str(path), expected["sha256"], expected["bytes"]), f"{subject} producer identity mismatch")
        if subject == "binary":
            require(path == binary and digest == expected["sha256"] and path.stat().st_size == expected["bytes"],
                    "incorrect frontend subject")
        else:
            body, _ = physical(path, 64 * 1048576)
            require(len(body) == expected["bytes"] and sha256(body).hexdigest() == expected["sha256"],
                    "incorrect dispatcher subject")
    return binary, digest, stamp(binary.lstat()), release, signed_stamp

def fixture_paths():
    def parse(path):
        return json.loads(physical(path, 2 * 1048576)[0])
    engine = parse(LIBRARY / "🏗️build/🔧️tools/🐙️semio/🧬️schema/🔣️.json")["definitions"]
    partition = parse(LIBRARY / "⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json")["partitions"]["products"]
    storage = parse(STORAGE / "🧬️schema/🔣️.json")["definitions"]
    image = storage["ImageProtocol"]["const"]
    holder = ROOT / partition["directory"]
    mount = holder / image["mountDirectory"]
    action = mount / engine["Policy"]["const"]["ledgerDirectory"]
    journal = mount / storage["FundingInitializationProtocol"]["const"]["journalName"]
    receipt = mount / "products.json"
    maximum = engine["ActionReceiptPolicy"]["const"]["maximumBytes"]
    fixture = action / "ac" / KEY[:2] / (KEY + ".json")
    missing = action / "ac" / ZERO[:2] / (ZERO + ".json")
    empty = engine["ActionReceiptPolicy"]["const"]["emptyOutputsDigest"]
    return holder, mount, action, journal, receipt, maximum, fixture, missing, empty

def snapshot(paths):
    holder, mount, action, journal, receipt, maximum, fixture, missing, empty = paths
    require(all(path.is_dir() and path.resolve(strict=True) == path for path in (holder, mount, action)),
            "mounted physical Products fixture is required")
    require(not missing.exists() and not missing.is_symlink(), "sentinel receipt already exists")
    action_bytes, action_stamp = physical(fixture, maximum)
    expected_entry = {"version":1,"key":KEY,"task":TASK,"files":[],"digest":empty}
    require(json.loads(action_bytes) == expected_entry and sha256(b"[]").hexdigest() == empty,
            "existing Go receipt does not match the fixed no-output fixture")
    charge, charge_stamp = physical(receipt, 2048)
    journal_bytes, journal_stamp = physical(journal, 1048576)
    quoted = json.loads(charge)
    require(set(quoted) == {"version","allocation","owner","bytes"} and quoted["version"] == 1
            and quoted["owner"] == "repository:products-store", "invalid original Products receipt")
    allocation = quoted["allocation"]
    require(isinstance(allocation, str) and re.fullmatch(r"[0-9a-f]{32}", allocation), "invalid Products allocation")
    events = [json.loads(line) for line in journal_bytes.splitlines()]
    associated = [event for event in events if event.get("id") == allocation
                  or event.get("allocation", {}).get("id") == allocation]
    require(len(associated) == 2 and associated[0] == {
                "type":"reserved","allocation":{"id":allocation,"owner":quoted["owner"],
                "kind":"artifact-publication","bytes":quoted["bytes"],"phase":"reserved"}}
            and associated[1] == {"type":"committed","id":allocation}, "different Products journal fixture")

    census = {}
    pending = [mount]
    while pending:
        path = pending.pop()
        facts = path.lstat()
        require(len(census) < 4096, "Products footprint would exceed the qualification bound")
        census[str(path.relative_to(mount))] = stamp(facts)
        if stat.S_ISDIR(facts.st_mode):
            with os.scandir(path) as entries:
                for entry in entries:
                    require(len(pending) + len(census) < 4096, "Products footprint would exceed the qualification bound")
                    pending.append(Path(entry.path))
    return (census, stamp(holder.lstat()), action_stamp, sha256(action_bytes).hexdigest(),
            charge_stamp, sha256(charge).hexdigest(), journal_stamp, sha256(journal_bytes).hexdigest(), quoted["bytes"])

def profile(stderr):
    phases = set()
    for line in stderr.splitlines():
        if not line.startswith(b"{"):
            continue
        try:
            row = json.loads(line)
        except (ValueError, UnicodeDecodeError):
            continue
        if isinstance(row, dict):
            for mark in row.get("rows", []):
                if isinstance(mark, dict) and isinstance(mark.get("phase"), str):
                    phases.add(mark["phase"])
    return phases

def query(binary, key, task, expected, expect_native):
    env = {**os.environ, "SEMIO_REPO_PROFILE":"json","SEMIO_FLEET_FETCH":"off","CARGO_NET_OFFLINE":"true",
           "SEMIO_WORKSPACE_ROOT":str(ROOT)}
    for name in ("SEMIO_SCRIPT_PROCESS_INVOCATION","SEMIO_SCRIPT_CAPABILITIES","SEMIO_RUNTIME","SEMIO_REPO_SEAL",
                 "SEMIO_KILL_LEDGER","SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_MACHINE_STATE_DIRECTORY"):
        env.pop(name, None)
    args = [binary,"--repo",ROOT,"--tool=semio","cache","status","--tasks","--json",
            "--task="+task,"--action-key="+key,"--language=en"]
    outside = Path(tempfile.gettempdir()).resolve(strict=True)
    if outside.is_relative_to(ROOT):
        outside = ROOT.parent
    deadline = 15 if expect_native else 40
    start = time.monotonic_ns()
    try:
        run = subprocess.run(args,cwd=outside,env=env,stdin=subprocess.DEVNULL,capture_output=True,timeout=deadline)
    except subprocess.TimeoutExpired:
        raise TimeoutError(f"public {expected} query exceeded {deadline}s without establishing its required backend") from None
    phases = profile(run.stderr)
    report = {"version":1,"tool":"semio","task":task,"key":key,"status":expected}
    rendered = (json.dumps(report,indent=2,ensure_ascii=False)+"\n").encode()
    require(run.returncode == 0 and run.stdout == rendered,
            f"unexpected public receipt for {expected}: exit {run.returncode}, stdoutBytes {len(run.stdout)}, expectedBytes {len(rendered)}, nativeMarker {MARKER in phases}")
    require((MARKER in phases) == expect_native, f"wrong public backend for {expected}")
    if expect_native:
        require(not any(phase.startswith(("door.capacity","cli.script","implementation.","dependencies.open"))
                        for phase in phases), "native action read entered managed or compiler phases")
    return {"status":expected,"task":task,"key":key,"stdoutSha256":sha256(rendered).hexdigest(),
            "native":expect_native,"elapsedMs":round((time.monotonic_ns()-start)/1000000,2)}

def main():
    parser = ArgumentParser()
    parser.add_argument("--producer",required=True)
    parser.add_argument("--source",required=True)
    parser.add_argument("--receipt",required=True)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--verify-only",action="store_true")
    mode.add_argument("--q4-control",action="store_true")
    args = parser.parse_args()
    require(not args.q4_control or (args.producer,args.source,args.receipt) == Q4, "unexpected decline control")
    binary,digest,before_binary,release,before_receipt=authenticated_release(args)
    paths = fixture_paths()
    before = snapshot(paths)
    if args.verify_only:
        print(json.dumps({"preflight":"verified","producer":args.producer,"source":args.source,"receipt":args.receipt,
                          "frontendSha256":digest,"productsChargeBytes":before[-1],"productsPaths":len(before[0])}))
        return
    cases = [(KEY,TASK,"matched")] if args.q4_control else [
        (KEY,TASK,"matched"),(KEY,TASK+"-wrong","missing"),(ZERO,"fixture:absent","missing")]
    result = []
    for key,task,status in cases:
        try:
            row = query(binary,key,task,status,not args.q4_control)
        finally:
            require(snapshot(paths) == before, f"Products mutated during {status} query")
            require(stamp(binary.lstat()) == before_binary and stamp(release.lstat()) == before_receipt,
                    "private release changed during qualification")
        result.append(row)
    print(json.dumps({"producer":args.producer,"source":args.source,"receipt":args.receipt,"frontendSha256":digest,
                      "productsChargeBytes":before[-1],"productsPaths":len(before[0]),"productsUnchanged":True,"checks":result}))

if __name__ == "__main__":
    main()

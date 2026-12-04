"""⏳️ Retry the exact native archive law once after a proven image-full terminal."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import shutil
import signal
import subprocess
import sys
import time

sys.dont_write_bytecode=True
from watch_priority_owners import alive,confirmed_alive,positive_pid

TICKET=Path(__file__).resolve().parent
ROOT=TICKET.parents[6]
GENERATED=TICKET/"🗑️generated"
ORIGINAL=GENERATED/"cad-native-archive-cancellation-cargo-exact.log"
CLAIM=GENERATED/"cad-native-archive-recovery-once.json"
ORIGINAL_OWNERS=(68368,68441,71237)
PRIORITY=(91944,91905,99635,6723,79442)
POLICY=ROOT/"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪫️relief/🧬️schema/🔣️.json"
HOST_PARTITION=ROOT/".cache/b/r"
MANIFEST="✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml"
TEST="load_budget::cancelling_the_demo_load_preserves_the_document_and_allows_reload"
COMMAND=["repo","cargo","--store=shared","--configuration=prototype","--parallelism=1","--","test","--manifest-path",MANIFEST,"-p","semio-s-artifact-cad-cad-editor","--test","cad_editor_import_media","--",TEST,"--exact","--test-threads=1","--nocapture"]
SNAPSHOT=re.compile(r"^Source snapshot (sha256:[a-f0-9]{12,64}): [^\n]+$",re.MULTILINE)
TERMINAL=re.compile(r"^Exact native CAD cancellation exit (-?\d+)$",re.MULTILINE)
FULL=re.compile(r"^\[repo cargo\] the compiler image is still full after the cleanup \([0-9.]+ GiB free of [0-9.]+ GiB\): the running lanes of other commands hold the space; wait for them or raise the rust partition in the budget policy$",re.MULTILINE)
EXECUTED=re.compile(r"^\s*Running\s+.*cad_editor_import_media|^\s*running \d+ tests?\b|^test .+ \.\.\. |^test result:|^thread .+ panicked",re.MULTILINE)


def passed(text):
    """✅️ Require one actual named passing law in the selected Cargo test binary."""
    binary=list(re.finditer(r"^\s*Running\s+.*cad_editor_import_media.*$",text,re.MULTILINE))
    runs=list(re.finditer(r"^running \d+ tests?$",text,re.MULTILINE))
    heartbeat=r"\[repo\] still working after [0-9]+ s; last phase started: source\.inventory\.imports\r?\n"
    tests=list(re.finditer(r"^test "+re.escape(TEST)+r" \.\.\. (?:"+heartbeat+r")?ok$",text,re.MULTILINE))
    test_rows=list(re.finditer(r"^test .+ \.\.\.",text,re.MULTILINE))
    results=list(re.finditer(r"^test result: ok\. 1 passed; 0 failed;[^\n]*$",text,re.MULTILINE))
    any_results=list(re.finditer(r"^test result:.*$",text,re.MULTILINE))
    if not len(binary)==len(runs)==len(tests)==len(test_rows)==len(results)==len(any_results)==1:return False
    return runs[0].group()=="running 1 test" and binary[0].start()<runs[0].start()<tests[0].start()<results[0].start()



def decide(text):
    """🛂️ Accept only a unique snapshot, exact terminal and unmistakable outcome."""
    snapshots=list(SNAPSHOT.finditer(text));terminals=list(TERMINAL.finditer(text))
    if len(snapshots)!=1 or len(terminals)!=1 or text[terminals[0].end():].strip():return "refuse"
    terminal=terminals[0];code=int(terminal.group(1));body=text[:terminal.start()]
    if code==0:return "passed" if passed(body) else "refuse"
    if code not in (1,101) or EXECUTED.search(body) or re.search(r"(?im)^.*(?:SIGTERM|SIGKILL|cancelled|process.execution.cancelled|timed? out).*$",body):return "refuse"
    errors=re.findall(r"(?m)^\s*error(?:\[E\d+\])?:[^\n]*$",body)
    space=re.compile(r"\(os error (?:28|112)\)|No space left on device|ENOSPC|There is not enough space on the disk")
    if errors:
        if not any(space.search(line) for line in errors):return "refuse"
        if any(not space.search(line) and not re.fullmatch(r"\s*error: could not compile .+",line) for line in errors):return "refuse"
    markers=list(FULL.finditer(body))
    if len(markers)!=1 or len(body)-markers[0].end()>8192:return "refuse"
    return "retry"


def stable_log(identity):
    """📜️ Hold the original file identity and require a stable complete read."""
    before=ORIGINAL.stat()
    if (before.st_dev,before.st_ino)!=identity:raise ValueError("original owner log identity changed")
    data=ORIGINAL.read_bytes();after=ORIGINAL.stat()
    if (after.st_dev,after.st_ino,after.st_size,after.st_mtime_ns)!=(before.st_dev,before.st_ino,before.st_size,before.st_mtime_ns):raise ValueError("original log changed during read")
    return data,hashlib.sha256(data).hexdigest()


def wait_ready(pids,warden,deadline,host_floor,say):
    """🛂️ Wait for actual owner absence, fresh clear warden and host free-space floor."""
    pending=set(pids)
    while time.monotonic()<deadline:
        for pid in tuple(pending):
            if not alive(pid):pending.remove(pid);say(f"Priority PID {pid} ended")
        if not pending:
            try:
                state=json.loads((warden/"state.json").read_text());age=time.time()*1000-state["atMs"]
                if state.get("mode")=="enforce" and state.get("hold") is False and 0<=age<15000 and confirmed_alive(state["pid"]) and shutil.disk_usage(HOST_PARTITION).free>=host_floor:return True
            except (OSError,ValueError,TypeError,KeyError):pass
        time.sleep(10)
    say(f"SKIPPED: priority owners, live clear warden or host floor unavailable: {sorted(pending)}");return False


def main():
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument("--label",required=True);parser.add_argument("--wait-pid",action="append",type=positive_pid,default=[]);parser.add_argument("--wait-seconds",type=int,default=43200);args=parser.parse_args()
    if not re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*",args.label) or len(args.label)>32 or not 1<=args.wait_seconds<=86400:parser.error("bounded label and wait required")
    path=GENERATED/f"cad-native-archive-recovery-{args.label}.log";retry=GENERATED/f"cad-native-archive-recovery-{args.label}-cargo.log"
    with path.open("x",encoding="utf-8",buffering=1) as log:
        def say(value):print(value,file=log,flush=True)
        say(f"Archive recovery PID {os.getpid()}; awaiting exact original owners {ORIGINAL_OWNERS}")
        try:stat=ORIGINAL.stat();identity=(stat.st_dev,stat.st_ino)
        except OSError as error:say(f"SKIPPED: original log unavailable: {error}");return 2
        deadline=time.monotonic()+args.wait_seconds;pending=set(ORIGINAL_OWNERS)
        while pending and time.monotonic()<deadline:
            pending={pid for pid in pending if alive(pid)}
            if pending:time.sleep(10)
        if pending:say(f"SKIPPED: original owners still present: {sorted(pending)}");return 124
        try:data,original_sha=stable_log(identity);outcome=decide(data.decode("utf-8"))
        except (OSError,ValueError,UnicodeError) as error:say(f"SKIPPED: original evidence unavailable: {error}");return 2
        if outcome=="refuse":say("SKIPPED: original terminal, snapshot or resource outcome is ambiguous");return 2
        if outcome=="passed":say("Original exact archive law passed; no recovery needed");return 0
        query=["repo","tools","exec","--light","bun","--","-e",'const p=require("./🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts");process.stdout.write(p.hostWardenDirectoryV1())']
        try:
            host_floor=json.loads(POLICY.read_text())["definitions"]["Protocol"]["const"]["criticalHostFreeBytes"]
            if type(host_floor) is not int or host_floor<=0:raise ValueError("valid native host floor required")
            warden=Path(subprocess.run(query,cwd=ROOT,check=True,capture_output=True,text=True,timeout=30).stdout.strip())
        except (OSError,ValueError,KeyError,TypeError,subprocess.SubprocessError) as error:say(f"SKIPPED: warden or official host floor unavailable: {error}");return 2
        say(f"Original typed image-full terminal {original_sha}; waiting for priority and host floor {host_floor} bytes")
        if not wait_ready((*PRIORITY,*args.wait_pid),warden,deadline,host_floor,say):return 124
        try:
            current,current_sha=stable_log(identity)
            if current_sha!=original_sha or decide(current.decode("utf-8"))!="retry":raise ValueError("original evidence changed")
            if retry.exists():raise ValueError("unique Cargo retry log required")
            with CLAIM.open("x",encoding="utf-8") as claim:json.dump({"version":1,"originalSha256":original_sha,"owners":ORIGINAL_OWNERS,"test":TEST,"label":args.label},claim);claim.flush();os.fsync(claim.fileno())
        except (OSError,ValueError,UnicodeError) as error:say(f"SKIPPED: recovery claim or original evidence refused: {error}");return 2
        owner=runpy.run_path(str(TICKET/"watch-paid-root-recovery.py"));env={**os.environ,"RUST_MIN_STACK":"67108864","SEMIO_LANGUAGE":"en"};env.pop("SEMIO_TEST_FILE_RESULT",None)
        say("Starting exact Cargo owner once: "+json.dumps(COMMAND,ensure_ascii=False)+"; log "+str(retry))
        try:
            with retry.open("x",encoding="utf-8",buffering=1) as child_log:
                code=owner["run_owned"](COMMAND,env,child_log)
                print(f"Exact native CAD cancellation exit {code}",file=child_log,flush=True)
        except OSError as error:say(f"Retry launch failed: {error}");return 2
        try:result=decide(retry.read_text(encoding="utf-8"))
        except (OSError,UnicodeError):result="refuse"
        if code!=0 or result!="passed":say(f"Retry exit {code}; exact named source-bound test pass absent");return code or 2
        say("Exact native archive law passed once on the retry snapshot");return 0


def terminate(_signum,_frame):
    """🛑️ Stop only the child owned by this watcher on interruption."""
    raise KeyboardInterrupt

if __name__=="__main__":
    signal.signal(signal.SIGTERM,terminate)
    try:raise SystemExit(main())
    except KeyboardInterrupt:raise SystemExit(130)

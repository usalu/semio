"""⏳️ Retry only proven unrun paid-root rows after the exact owner terminates."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
import time

sys.dont_write_bytecode=True
from watch_priority_owners import alive, confirmed_alive, positive_pid

TICKET=Path(__file__).resolve().parent
ROOT=TICKET.parents[6]
GENERATED=TICKET/"🗑️generated"
ORIGINAL=GENERATED/"cad-paid-root-and-window-kits-native-phased.log"
CLAIM=GENERATED/"cad-paid-root-recovery-once.json"
OWNER=6723
PRIORITY=(71237,68441,91944,91905,99635)
CAD="✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🧰️command-fixtures-and-retained-lanes/🦀️.rs"
WINDOW="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🦀️.rs"
TERMINAL=re.compile(r"^Paid root and Window Kits phased native exit (-?\d+)$",re.MULTILINE)
HEADROOM=re.compile(r"^(?:\[repo cargo\] waiting \d+s for compiler image headroom:|\[repo cargo\] waiting \d+ s for compiler image space: \d+(?:\.\d+)? GiB free of the \d+(?:\.\d+)? GiB a compile needs; other compiles or maintenance may still free it$)",re.MULTILINE)
TEST_ACTIVITY=re.compile(r"(?:^running \d+ tests?\b|^test result:|^test .+ \.\.\. |^\s*Compiling\s|^\s*Finished\s)",re.MULTILINE)


def classify(row):
    """🧾️ Accept only a passing row or strictly evidenced unexecuted capacity case."""
    if row.get("mode")!="cargo" or row.get("suite")!="cargo-test" or row.get("shared") or row.get("unverified"):
        return "refuse"
    status=row.get("status")
    if status=="passed":
        return "passed" if type(row.get("pass")) is int and row["pass"]>0 and type(row.get("fail")) is int and row["fail"]==0 and not row.get("notRun") else "refuse"
    counts_absent="pass" not in row and "fail" not in row
    counts_zero=type(row.get("pass")) is int and type(row.get("fail")) is int and row["pass"]==0 and row["fail"]==0
    if not counts_absent and not counts_zero:return "refuse"
    if status=="not-run" and row.get("notRun")=="capacity" and type(row.get("seconds")) in (int,float) and row["seconds"]==0:
        return "retry"
    if status!="failed":return "refuse"
    error=row.get("error");tail=row.get("tail")
    if not isinstance(error,str) or not isinstance(tail,str):return "refuse"
    outer=re.fullmatch(re.escape(row["file"])+r" exceeded its deadline of [1-9]\d* s",error)
    owned=re.fullmatch(r"test-file-cargo-test exceeded its ([1-9]\d*) ms time limit and was stopped",error)
    if not outer and not (owned and 900000<int(owned.group(1))<=7200000):return "refuse"
    markers=list(HEADROOM.finditer(tail))
    if not markers or len(tail)-markers[-1].start()>2048 or TEST_ACTIVITY.search(tail):return "refuse"
    return "retry"


def decide(text):
    """🛂️ Refuse missing, mixed, repeated or contradictory source-bound outcomes."""
    terminals=list(TERMINAL.finditer(text))
    if len(terminals)!=1 or text[terminals[0].end():].strip():return None
    exit_code=int(terminals[0].group(1));decoder=json.JSONDecoder();documents=[]
    for match in re.finditer(r"(?m)^\{",text[:terminals[0].start()]):
        try:value,_=decoder.raw_decode(text,match.start())
        except (ValueError,TypeError):continue
        if isinstance(value,dict) and type(value.get("version")) is int and value.get("version")==1 and isinstance(value.get("files"),list):documents.append(value)
    if len(documents)!=1:return None
    doc=documents[0];rows=doc["files"]
    if len(rows)!=2 or any(not isinstance(row,dict) or not isinstance(row.get("file"),str) for row in rows):return None
    by_file={row.get("file"):row for row in rows}
    if set(by_file)!={CAD,WINDOW}:return None
    kinds=[classify(by_file[file]) for file in (CAD,WINDOW)]
    if "refuse" in kinds:return None
    counts={key:sum(row.get("status")==status for row in rows) for key,status in (("passed","passed"),("failed","failed"),("skipped","skipped"),("notRun","not-run"))}
    expected_status="failed" if counts["failed"] else "incomplete" if counts["notRun"] else "passed"
    expected_exit={"passed":0,"failed":1,"incomplete":3}[expected_status]
    reported=doc.get("counts")
    if not isinstance(reported,dict) or any(type(value) is not int for value in reported.values()) or reported!=counts or doc.get("status")!=expected_status or exit_code!=expected_exit:return None
    return [file for file,kind in zip((CAD,WINDOW),kinds) if kind=="retry"]


RUNNER_LOST_JOB="67beca27-2223-4847-9faa-8e76f92ea1d7"
PREVIOUS_RECOVERY_PID=79442
RUNNER_LOST_WITNESS=GENERATED/"cad-paid-root-runner-lost-scheduler.json"


def decide_runner_lost(text):
    """🧾️ Admit fresh verification only from the exact unstructured lost-runner terminal."""
    terminals=list(TERMINAL.finditer(text))
    if len(terminals)!=1 or terminals[0].group(1)!="1" or text[terminals[0].end():].strip():return None
    if len(re.findall(r"(?m)^error: scheduler lost the job runner; resubmit$",text))!=1:return None
    if re.findall(r"(?m)^Source snapshot (sha256:[a-f0-9]+):",text)!=["sha256:a39b47ad070f"]:return None
    if re.findall(r"(?m)^Result is bound to source snapshot (sha256:[a-f0-9]+) \(root\)\.$",text)!=["sha256:a39b47ad070f"]:return None
    decoder=json.JSONDecoder()
    for match in re.finditer(r"(?m)^\{",text):
        try:value,_=decoder.raw_decode(text,match.start())
        except (ValueError,TypeError):continue
        if isinstance(value,dict) and isinstance(value.get("files"),list):return None
    return [CAD,WINDOW]


def runner_lost_scheduler(value,original_sha):
    """🧷️ Validate the independently captured scheduler terminal and original log binding."""
    if not isinstance(value,dict) or set(value)!={"version","observedAtMs","scheduler","originalSha256"} or value.get("version")!=1 or type(value.get("observedAtMs")) is not int or value.get("originalSha256")!=original_sha:return False
    row=value.get("scheduler")
    return isinstance(row,dict) and set(row)=={"jobId","key","exit","atMs","tickets","estimateClass"} and row.get("jobId")==RUNNER_LOST_JOB and row.get("key")=="test-file "+CAD+"#ed897ace19a2@0f2bb45a6372f31b" and row.get("exit")=="runner-lost" and type(row.get("atMs")) is int and 0<row["atMs"]<=value["observedAtMs"] and row.get("tickets")==[RUNNER_LOST_JOB] and row.get("estimateClass")=="test-file:cargo-test"


def stable_witness(identity=None):
    """📜️ Bind the scheduler witness to stable bytes and inode."""
    before=RUNNER_LOST_WITNESS.stat()
    if identity is not None and (before.st_dev,before.st_ino)!=identity:raise ValueError("scheduler witness identity changed")
    data=RUNNER_LOST_WITNESS.read_bytes();after=RUNNER_LOST_WITNESS.stat()
    if (after.st_dev,after.st_ino,after.st_size,after.st_mtime_ns)!=(before.st_dev,before.st_ino,before.st_size,before.st_mtime_ns):raise ValueError("scheduler witness changed while reading")
    return json.loads(data),hashlib.sha256(data).hexdigest(),(before.st_dev,before.st_ino)


def stable_log(identity):
    """📜️ Require the same stable original log and exactly one terminal result."""
    before=ORIGINAL.stat()
    if (before.st_dev,before.st_ino)!=identity:raise ValueError("original owner log identity changed")
    data=ORIGINAL.read_bytes();after=ORIGINAL.stat()
    if (after.st_dev,after.st_ino,after.st_size,after.st_mtime_ns)!=(before.st_dev,before.st_ino,before.st_size,before.st_mtime_ns):raise ValueError("original owner log changed while reading")
    return data,hashlib.sha256(data).hexdigest()


def wait_clear(pids,warden,deadline,say):
    """⏳️ Wait for confirmed absence and a fresh positively live clear warden."""
    pending=set(pids)
    while time.monotonic()<deadline:
        for pid in tuple(pending):
            if not alive(pid):pending.remove(pid);say(f"Priority PID {pid} ended")
        if not pending:
            try:
                state=json.loads((warden/"state.json").read_text());age=time.time()*1000-state["atMs"]
                if state.get("mode")=="enforce" and state.get("hold") is False and 0<=age<15000 and confirmed_alive(state["pid"]):return True
            except (OSError,ValueError,TypeError,KeyError):pass
        time.sleep(10)
    say(f"SKIPPED: priority owners or live clear warden unavailable: {sorted(pending)}");return False


def exact_retry_result(path,file):
    """📋️ Require the exact non-shared, nonempty successful local test receipt."""
    try:doc=json.loads(path.read_text())
    except (OSError,ValueError):return False
    if not isinstance(doc,dict):return False
    rows=doc.get("files")
    if doc.get("version")!=1 or doc.get("status")!="passed" or not isinstance(rows,list) or len(rows)!=1 or not isinstance(rows[0],dict):return False
    row=rows[0]
    return row.get("file")==file and classify(row)=="passed" and not row.get("ranOn")


def run_owned(command,environment,log):
    """🚀️ Run the one owned standard command with bounded tree cleanup."""
    group={"creationflags":subprocess.CREATE_NEW_PROCESS_GROUP} if os.name=="nt" else {"start_new_session":True}
    child=subprocess.Popen(command,cwd=ROOT,env=environment,stdout=log,stderr=subprocess.STDOUT,**group)
    try:
        try:return child.wait(timeout=21600)
        except subprocess.TimeoutExpired:return 124
    finally:
        if child.poll() is None:
            try:
                if os.name=="nt":child.send_signal(signal.CTRL_BREAK_EVENT)
                else:os.killpg(child.pid,signal.SIGTERM)
            except (OSError,ValueError):child.terminate()
            try:child.wait(timeout=30)
            except subprocess.TimeoutExpired:
                if os.name=="nt":child.kill()
                else:
                    try:os.killpg(child.pid,signal.SIGKILL)
                    except ProcessLookupError:pass
                child.wait()



def main():
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument("--label",required=True);parser.add_argument("--wait-pid",type=positive_pid,action="append",default=[]);parser.add_argument("--wait-seconds",type=int,default=43200);parser.add_argument("--runner-lost",action="store_true");parser.add_argument("--previous-watcher-pid",type=positive_pid);args=parser.parse_args()
    if args.runner_lost != (args.previous_watcher_pid is not None) or args.runner_lost and args.previous_watcher_pid!=PREVIOUS_RECOVERY_PID:parser.error("runner-lost requires the exact previous watcher PID")
    if not re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*",args.label) or len(args.label)>32 or not 1<=args.wait_seconds<=86400:parser.error("bounded label and wait required")
    path=GENERATED/f"cad-paid-root-recovery-{args.label}.log"
    with path.open("x",encoding="utf-8",buffering=1) as log:
        def say(value):print(value,file=log,flush=True)
        say(f"Recovery PID {os.getpid()}; awaiting exact original PID {OWNER}")
        try:stat=ORIGINAL.stat();identity=(stat.st_dev,stat.st_ino)
        except OSError as error:say(f"SKIPPED: original log unavailable: {error}");return 2
        deadline=time.monotonic()+args.wait_seconds
        while alive(OWNER) and time.monotonic()<deadline:time.sleep(10)
        if alive(OWNER):say("SKIPPED: original owner did not end within the wait bound");return 124
        try:
            data,original_sha=stable_log(identity);decision=decide_runner_lost if args.runner_lost else decide;pending=decision(data.decode("utf-8"))
            witness_sha=witness_identity=None
            if args.runner_lost:
                if alive(args.previous_watcher_pid):raise ValueError("previous recovery watcher is still alive")
                witness,witness_sha,witness_identity=stable_witness()
                if not runner_lost_scheduler(witness,original_sha):raise ValueError("exact scheduler terminal witness refused")
        except (OSError,ValueError,UnicodeError) as error:say(f"SKIPPED: original evidence unavailable: {error}");return 2
        if pending is None:say("SKIPPED: original terminal or exact structured rows are ambiguous");return 2
        if not pending:say("Original exact two-row result passed; no recovery needed");return 0
        say(("Fresh independent verification; original has no test verdict; scopes " if args.runner_lost else "Eligible exact rows ")+json.dumps(pending,ensure_ascii=False)+"; original sha256 "+original_sha)
        query=["repo","tools","exec","--light","bun","--","-e",'const p=require("./🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts");process.stdout.write(p.hostWardenDirectoryV1())']
        try:warden=Path(subprocess.run(query,cwd=ROOT,check=True,capture_output=True,text=True,timeout=30).stdout.strip())
        except (OSError,subprocess.SubprocessError) as error:say(f"SKIPPED: warden discovery failed: {error}");return 2
        if not wait_clear((*PRIORITY,*args.wait_pid),warden,deadline,say):return 124
        try:
            current,current_sha=stable_log(identity)
            if current_sha!=original_sha or decision(current.decode("utf-8"))!=pending:raise ValueError("original evidence changed")
            if args.runner_lost:
                if alive(args.previous_watcher_pid):raise ValueError("previous recovery watcher is still alive")
                witness,current_witness_sha,_=stable_witness(witness_identity)
                if current_witness_sha!=witness_sha or not runner_lost_scheduler(witness,original_sha):raise ValueError("scheduler evidence changed")
            results=[GENERATED/f"cad-paid-root-recovery-{args.label}-{index}.json" for index in range(len(pending))]
            retry_logs=[GENERATED/f"cad-paid-root-recovery-{args.label}-{index}.log" for index in range(len(pending))]
            if any(path.exists() for path in (*results,*retry_logs)):raise ValueError("unique result and log paths required")
            with CLAIM.open("x",encoding="utf-8") as claim:json.dump({"version":1,"owner":OWNER,"originalSha256":original_sha,"files":pending,"label":args.label,"mode":"runner-lost-fresh" if args.runner_lost else "retry","schedulerWitnessSha256":witness_sha},claim);claim.flush();os.fsync(claim.fileno())
        except (OSError,ValueError,UnicodeError) as error:say(f"SKIPPED: recovery claim or original evidence refused: {error}");return 2
        failures=[]
        for index,(file,result,retry_log) in enumerate(zip(pending,results,retry_logs)):
            try:
                current,current_sha=stable_log(identity)
                if current_sha!=original_sha or decision(current.decode("utf-8"))!=pending:raise ValueError("original evidence changed before retry")
                if args.runner_lost:
                    witness,current_witness_sha,_=stable_witness(witness_identity)
                    if current_witness_sha!=witness_sha or not runner_lost_scheduler(witness,original_sha):raise ValueError("scheduler evidence changed before verification")
                command=["repo","test-file","--lang=en","--json","--",file]
                env={**os.environ,"SEMIO_LANGUAGE":"en","SEMIO_TEST_FILE_OFFLOAD":"never","SEMIO_TEST_FILE_RESULT":str(result)}
                say("Starting one standard local retry "+json.dumps(command,ensure_ascii=False)+"; result "+str(result)+"; log "+str(retry_log))
                with retry_log.open("x",encoding="utf-8",buffering=1) as child_log:code=run_owned(command,env,child_log)
            except (OSError,ValueError,UnicodeError) as error:say(f"Retry launch or custody failed: {error}");return 2
            say(f"Retry {index} exit {code}")
            if code!=0 or not exact_retry_result(result,file):failures.append((file,code));say("Recovery lacks an exact executed passing receipt")
        if failures:say("One or more eligible rows failed: "+json.dumps(failures,ensure_ascii=False));return 1
        say("Recovered each eligible row once; original successful rows retained");return 0

def terminate(_signum,_frame):
    """🛑️ Stop only the child owned by this watcher on interruption."""
    raise KeyboardInterrupt

if __name__=="__main__":
    signal.signal(signal.SIGTERM,terminate)
    try:raise SystemExit(main())
    except KeyboardInterrupt:raise SystemExit(130)

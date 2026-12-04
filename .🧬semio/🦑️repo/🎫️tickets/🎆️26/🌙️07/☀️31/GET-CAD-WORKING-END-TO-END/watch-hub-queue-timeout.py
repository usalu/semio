"""⏳️ Observe the exact queued Hub ticket before a guarded timeout continuation."""
import hashlib,json,os,re,runpy,shutil,subprocess,time
from pathlib import Path
from watch_priority_owners import alive,confirmed_alive

TICKET=Path(__file__).resolve().parent
RUNNER=runpy.run_path(str(TICKET/"watch-cad-managed-after-warm.py"))
ROOT=RUNNER["ROOT"];OUT=RUNNER["OUTPUT"]
PHASE,COMMAND=RUNNER["PHASES"][0]
ARCHIVED_COMMAND=tuple(json.loads((TICKET/"hub-archived-command.json").read_text(encoding="utf-8")))
JOB="f8d871cc-7148-4c62-905b-b5b9b5101099"
KEY="run os-hub-ts:two-client-e2e#e3b4e680aabe@7239fcbc6de7eb9b"
OWNER=58751;WATCH=60321
PRIORITY=[60321,60304,73315,73304,74180,74162,87832,87813,24913,24867,66430,66388,5688,5672,59194,59183]
FALLBACKS=["cad-managed-after-graph-handover","cad-managed-after-graph-handover-rendered","cad-managed-after-graph-handover-restored"]
PREVIOUS="cad-managed-after-warm-gated-2"
LABEL="cad-managed-after-queue-timeout-2"

def inspect_event(event):
    """🧭 Classify only the exact queued ticket; unrelated events preserve continuity."""
    kind=event.get("type");job=event.get("jobId");ticket=event.get("ticket")
    if job==JOB and kind in ("started","submitted","attached","completed"):return "refuse"
    if job==JOB and kind=="expired":return "terminal"
    if ticket==JOB and kind in ("cancelled","lost"):return "terminal"
    return "continue"

def original_terminal(lines):
    """🧾 Require a single timeout and the original exact selected phase."""
    starts=[line for line in lines if line.startswith("Starting "+PHASE+": ")]
    terms=[line for line in lines if re.fullmatch(r"hub-authenticated exit -?[0-9]+",line)]
    return starts==["Starting "+PHASE+": "+json.dumps(ARCHIVED_COMMAND,ensure_ascii=False)] and terms==["hub-authenticated exit 124"]

def stable_read(directory):
    """📚️ Read an unchanged checkpoint around one complete journal sample."""
    for _ in range(8):
        first=(directory/"state.json").read_bytes();journal=(directory/"log.ndjson").read_bytes();second=(directory/"state.json").read_bytes()
        if first==second:return json.loads(first),journal
    raise ValueError("unstable scheduler checkpoint")

def consume(journal,cursor,record):
    """🔢️ Require every post-checkpoint sequence and retain actual event bytes."""
    complete=journal.rsplit(b"\n",1)[0] if not journal.endswith(b"\n") else journal
    terminal=False;previous=0
    for line in complete.splitlines():
        row=json.loads(line);n=row["n"]
        if type(n) is not int or n<=previous:raise ValueError("scheduler journal sequence is not strictly increasing")
        previous=n
        if n<=cursor:continue
        if n!=cursor+1:raise ValueError("scheduler journal gap")
        cursor=n;record.write(line+b"\n");decision=inspect_event(row["e"])
        if decision=="refuse":raise ValueError("target started, attached, resubmitted or completed")
        if decision=="terminal":terminal=True
    record.flush();return cursor,terminal

def main():
    query=["repo","tools","exec","--light","bun","--","-e","const s=require(\"./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/💾️store/🟦️.ts\");process.stdout.write(s.schedulerDirectoryV1())"]
    directory=Path(subprocess.run(query,cwd=ROOT,check=True,capture_output=True,text=True,timeout=30).stdout.strip())
    with (OUT/(LABEL+"-watch.log")).open("x",encoding="utf8",buffering=1) as log:
        def say(line):print(line,file=log,flush=True)
        try:
            if not confirmed_alive(OWNER) or not confirmed_alive(WATCH):raise ValueError("original owner is not live")
            snap,journal=stable_read(directory);state=snap["state"];job=state["jobs"][JOB];tickets=job["tickets"]
            if job["status"]!="queued" or job["key"]!=KEY or job.get("runner") is not None or job.get("startedAt") is not None or state["ticketJob"].get(JOB)!=JOB or set(tickets)!={JOB} or tickets[JOB]["state"]!="live" or tickets[JOB]["workspace"]!=str(ROOT) or tickets[JOB].get("process",{}).get("pid")!=OWNER:raise ValueError("initial queued ticket identity differs")
            expected_start="Starting "+PHASE+": "+json.dumps(ARCHIVED_COMMAND,ensure_ascii=False)
            history=(OUT/(PREVIOUS+"-watch.log")).read_text().splitlines()
            if [x for x in history if x.startswith("Starting "+PHASE+": ")]!=[expected_start]:raise ValueError("original command differs")
            initial={"version":1,"checkpoint":snap["n"],"job":job,"snapshotSha256":hashlib.sha256(json.dumps(snap,sort_keys=True,separators=(",",":")).encode()).hexdigest()}
            (OUT/(LABEL+"-initial.json")).write_text(json.dumps(initial,ensure_ascii=False,indent=2)+"\n")
            say("Observer PID %d; exact queued job %s checkpoint %d; waiting priorities %s"%(os.getpid(),JOB,snap["n"],PRIORITY))
            cursor=snap["n"];terminal=False;deadline=time.monotonic()+28800
            with (OUT/(LABEL+"-journal.jsonl")).open("xb",buffering=0) as record:
                cursor,done=consume(journal,cursor,record);terminal|=done
                while not terminal and time.monotonic()<deadline:
                    snap,journal=stable_read(directory)
                    if snap["n"]>cursor:raise ValueError("scheduler compaction advanced beyond observed sequence")
                    cursor,done=consume(journal,cursor,record);terminal|=done
                    if not terminal:time.sleep(0.25)
            if not terminal:raise ValueError("target terminal not observed before deadline")
            status=json.loads(subprocess.run(["repo","scheduler","status","--json","--lang=en"],cwd=ROOT,check=True,capture_output=True,text=True,timeout=30).stdout)
            finished=[row for row in status.get("finished",[]) if row.get("jobId")==JOB]
            if len(finished)!=1 or finished[0].get("key")!=KEY or finished[0].get("tickets")!=[JOB] or finished[0].get("exit") not in ("cancelled","expired"):raise ValueError("exact scheduler ticket terminal is unavailable or differs")
            say("Observed exact queued ticket terminal through sequence %d with no start"%cursor)
            while time.monotonic()<deadline:
                old=(OUT/(PREVIOUS+"-watch.log")).read_text().splitlines()
                if any(re.match(r"^hub-authenticated exit (?!124$)",x) for x in old):raise ValueError("original Hub did not time out")
                if not alive(OWNER) and not any(alive(pid) for pid in PRIORITY) and original_terminal(old):break
                time.sleep(5)
            else:raise ValueError("original terminal or priority owners did not retire")
            for label in FALLBACKS:
                f=OUT/(label+"-watch.log")
                if any(line.startswith("Starting "+PHASE+": ") for line in f.read_text().splitlines()) or any((OUT/(label+"-"+PHASE+"."+stream+".log")).exists() for stream in ("stdout","stderr")):raise ValueError("previous fallback submitted")
            text="\n".join((OUT/(PREVIOUS+"-"+PHASE+"."+stream+".log")).read_text(encoding="utf8",errors="replace") for stream in ("stdout","stderr"))
            if re.search(r"(?m)^\s*(?:RUN v[0-9]|Test Files\s)|Running target two-client-e2e for project os-hub-ts",text) or RUNNER["hub_result_passed"](text):raise ValueError("original test started")
            warden_query=["repo","tools","exec","--light","bun","--","-e","const p=require(\"./🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts\");process.stdout.write(p.hostWardenDirectoryV1())"]
            warden=Path(subprocess.run(warden_query,cwd=ROOT,check=True,capture_output=True,text=True,timeout=30).stdout.strip())
            policy=json.loads(RUNNER["GRAPH_POLICY"].read_text());minimum=policy["definitions"]["OptionalQuota"]["definitions"]["DefaultPolicy"]["const"]["minimumAvailableBytes"]
            if not RUNNER["wait_ready"]([],warden,minimum,deadline,say):raise ValueError("resource gate did not clear")
            status=json.loads(subprocess.run(["repo","scheduler","status","--json","--lang=en"],cwd=ROOT,check=True,capture_output=True,text=True,timeout=30).stdout)
            if any(str(job.get("key","")).startswith(("run os-hub-ts:two-client-e2e","run os-hub-ts:test-authenticated-cad")) for job in status.get("running",[])+status.get("queued",[])):raise ValueError("an existing Hub phase remains queued or running")
            if alive(OWNER) or any(alive(pid) for pid in PRIORITY):raise ValueError("priority owner returned")
            say("Exact timeout, no-start journal and retired priorities verified; dispatching only authenticated Hub phase")
            return RUNNER["execute"](PHASE,COMMAND,say,LABEL)
        except (OSError,ValueError,KeyError,TypeError,json.JSONDecodeError,subprocess.SubprocessError) as error:
            say("REFUSED: "+str(error));return 2

if __name__=="__main__":raise SystemExit(main())

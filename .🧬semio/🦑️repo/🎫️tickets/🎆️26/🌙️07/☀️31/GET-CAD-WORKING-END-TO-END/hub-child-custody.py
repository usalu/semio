"""🔎️ Record one observer-owned Hub scheduler submission without starting work."""
import hashlib,json,os,re,runpy,subprocess,time
from pathlib import Path

HERE=Path(__file__).resolve().parent
RUNNER=runpy.run_path(str(HERE/"watch-cad-managed-after-warm.py"))
ROOT=RUNNER["ROOT"];OUT=RUNNER["OUTPUT"]
PHASE=RUNNER["PHASES"][0][0];COMMAND=tuple(json.loads((HERE/"hub-archived-command.json").read_text(encoding="utf-8")))
LABEL="cad-managed-after-queue-timeout-2"
OBSERVER=32544;WRAPPER=32485
RECEIPT=OUT/(LABEL+"-hub-job.json")
JOURNAL=OUT/(LABEL+"-hub-job-reanchor-v2-events.jsonl")
ARM=OUT/(LABEL+"-hub-job-reanchor-v2-arm.json")
TARGET="run os-hub-ts:two-client-e2e#"
COMMAND_TEXT=" ".join(COMMAND)
START="Starting "+PHASE+": "+json.dumps(COMMAND,ensure_ascii=False)
UUID=re.compile(r"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$")
KEY=re.compile(r"^run os-hub-ts:two-client-e2e#[0-9a-f]{12}@[0-9a-f]{16,64}$")


def process(pid):
    """🪪️ Capture the first-party-compatible process birth and its live parent/command."""
    if os.name=="nt" or type(pid) is not int or pid<=0:raise ValueError("process identity unavailable")
    def ps(field):
        value=subprocess.run(["ps","-ww","-o",field+"=","-p",str(pid)],capture_output=True,text=True,timeout=3,env={**os.environ,"LC_ALL":"C"})
        if value.returncode!=0 or not value.stdout.strip():raise ValueError("process identity unavailable")
        return value.stdout.strip()
    return {"pid":pid,"ppid":int(ps("ppid")),"start":ps("lstart"),"command":ps("command")}


def lineage(pid,observer_birth,wrapper_birth,read=process):
    """🧬️ Prove the submitted process still descends from the exact live observer."""
    result=[];seen=set()
    while True:
        if pid in seen or len(result)>=32:raise ValueError("invalid process ancestry")
        seen.add(pid);row=read(pid);result.append(row)
        if pid==OBSERVER:
            if row["start"]!=observer_birth or row["ppid"]!=WRAPPER:raise ValueError("observer identity differs")
            wrapper=read(WRAPPER)
            if wrapper["start"]!=wrapper_birth:raise ValueError("wrapper identity differs")
            result.append(wrapper);return result
        if row["ppid"]<=1:raise ValueError("request does not descend from observer")
        pid=row["ppid"]


def match_event(event,observer_birth,wrapper_birth,read=process):
    """🎯️ Match exact target, ticket identity, requester birth, ancestry and command."""
    if event.get("type")=="attached" and str(event.get("jobId","")):
        return None
    if event.get("type")!="submitted":return None
    request=event.get("request",{});key=request.get("key","")
    if not isinstance(key,str) or not key.startswith(TARGET):return None
    job=event.get("jobId");ticket=request.get("id");identity=request.get("process",{})
    if not isinstance(job,str) or not UUID.fullmatch(job) or ticket!=job or not KEY.fullmatch(key) or request.get("workspace")!=str(ROOT):raise ValueError("target submit identity invalid")
    pid=identity.get("pid");birth=identity.get("start")
    if type(pid) is not int or not isinstance(birth,str) or not birth:raise ValueError("request process identity absent")
    chain=lineage(pid,observer_birth,wrapper_birth,read)
    if chain[0]["start"]!=birth or COMMAND_TEXT not in chain[0]["command"]:raise ValueError("request process birth or command differs")
    return {"jobId":job,"ticket":ticket,"key":key,"workspace":request["workspace"],"process":identity,"lineage":chain}


def verify_receipt(path=RECEIPT):
    """🔐️ Recheck the retained evidence; captured process ancestry is an observation at submit time."""
    value=json.loads(Path(path).read_text(encoding="utf8"));row=value["submit"];event=row["event"]
    if set(value)!={"version","observer","wrapper","checkpoint","baselineSequence","finalSequence","journalSha256","armSha256","phaseStart","jobId","ticket","key","lineage","submit"}:raise ValueError("receipt fields differ")
    arm_bytes=ARM.read_bytes();arm=json.loads(arm_bytes)
    if hashlib.sha256(arm_bytes).hexdigest()!=value.get("armSha256") or arm.get("version")!=1 or any(str(job.get("key","")).startswith(TARGET) for job in arm.get("running",[])+arm.get("queued",[])):raise ValueError("arming scheduler evidence differs")
    if type(event.get("at")) is not int or event["at"]<arm.get("atMs",0):raise ValueError("submit predates arming")
    if "watch-hub-queue-timeout.py" not in value.get("observer",{}).get("command",""):raise ValueError("observer command differs")
    if value.get("version")!=1 or value.get("observer",{}).get("pid")!=OBSERVER or value.get("wrapper",{}).get("pid")!=WRAPPER or value.get("phaseStart")!=START:raise ValueError("receipt authority differs")
    proof=JOURNAL.read_bytes()
    if hashlib.sha256(proof).hexdigest()!=value.get("journalSha256"):raise ValueError("receipt journal digest differs")
    final,rows=events_after(proof,value["baselineSequence"])
    if final!=value.get("finalSequence") or not any(item["n"]==row.get("sequence") and item["e"]==event for item in rows):raise ValueError("receipt journal does not contain its exact event")
    candidates=[item for item in rows if item["e"].get("type")=="submitted" and str(item["e"].get("request",{}).get("key","")).startswith(TARGET)]
    if len(candidates)!=1 or candidates[0]["e"]!=event:raise ValueError("receipt journal target is ambiguous")
    starts=[line for line in (OUT/(LABEL+"-watch.log")).read_text().splitlines() if line.startswith("Starting "+PHASE+": ")]
    if starts!=[START]:raise ValueError("observer phase evidence differs")
    raw=json.dumps(event,ensure_ascii=False,sort_keys=True,separators=(",",":")).encode()
    if row.get("eventSha256")!=hashlib.sha256(raw).hexdigest() or type(row.get("sequence")) is not int or row["sequence"]<=value["checkpoint"]:raise ValueError("receipt event digest or sequence differs")
    chain=value["lineage"]
    if not isinstance(chain,list) or len(chain)<2 or len(chain)>33 or chain[-2]!=value["observer"] or chain[-1]!=value["wrapper"]:raise ValueError("receipt ancestry differs")
    if len({entry["pid"] for entry in chain})!=len(chain) or any(chain[i]["ppid"]!=chain[i+1]["pid"] for i in range(len(chain)-1)):raise ValueError("receipt ancestry not contiguous")
    lookup={item["pid"]:item for item in chain}
    matched=match_event(event,chain[-2]["start"],chain[-1]["start"],lambda pid:lookup[pid])
    if matched is None or matched["lineage"]!=chain or matched["jobId"]!=value.get("jobId") or matched["key"]!=value.get("key") or matched["ticket"]!=value.get("ticket"):raise ValueError("receipt submit differs")
    return {"jobId":matched["jobId"],"key":matched["key"],"sequence":row["sequence"],"receiptSha256":hashlib.sha256(Path(path).read_bytes()).hexdigest()}


def stable_read(directory):
    """📚️ Read one consistent scheduler checkpoint and complete available journal."""
    for _ in range(8):
        first=(directory/"state.json").read_bytes();journal=(directory/"log.ndjson").read_bytes();second=(directory/"state.json").read_bytes()
        if first==second:return json.loads(first),journal
    raise ValueError("unstable checkpoint")


def events_after(journal,cursor):
    """🔢️ Require ordered, contiguous events; an incomplete last line is retried."""
    complete=journal.rpartition(b"\n")[0] if not journal.endswith(b"\n") else journal
    previous=0;events=[]
    for line in complete.splitlines():
        row=json.loads(line);n=row["n"]
        if type(n) is not int or n<=previous:raise ValueError("nonmonotonic journal")
        previous=n
        if n<=cursor:continue
        if n!=cursor+1:raise ValueError("journal gap")
        cursor=n;events.append(row)
    return cursor,events


def phase_started(log):
    """🔔️ Read the exact line flushed by the observer before it starts a child."""
    starts = [line for line in log.read_text(encoding="utf-8").splitlines() if line.startswith("Starting " + PHASE + ": ")]
    if not starts:
        return False
    if starts != [START]:
        raise ValueError("observer phase command differs")
    return True


def capture_mode(checkpoint, cursor, before, after, seen):
    """📍️ Allow a fresh checkpoint only while both observations predate dispatch."""
    if (before and not after) or (seen and not before):
        raise ValueError("observer phase evidence disappeared")
    if not before and not after:
        return "reanchor"
    if checkpoint > cursor:
        raise ValueError("journal compacted beyond observed sequence during dispatch")
    return "follow"


def main():
    if RECEIPT.exists() or JOURNAL.exists() or ARM.exists():
        raise ValueError("custody output already exists")
    observer = process(OBSERVER)
    wrapper = process(WRAPPER)
    if observer["ppid"] != WRAPPER or "watch-hub-queue-timeout.py" not in observer["command"]:
        raise ValueError("observer identity unavailable")
    log = OUT / (LABEL + "-watch.log")
    if phase_started(log):
        raise ValueError("observer already submitted")
    query = ["repo", "tools", "exec", "--light", "bun", "--", "-e",
             'const s=require("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/💾️store/🟦️.ts");process.stdout.write(s.schedulerDirectoryV1())']
    directory = Path(subprocess.run(query, cwd=ROOT, check=True, capture_output=True, text=True, timeout=30).stdout.strip())
    status_bytes = subprocess.run(
        ["repo", "scheduler", "status", "--json", "--lang=en"], cwd=ROOT, check=True,
        capture_output=True, timeout=30,
    ).stdout
    status = json.loads(status_bytes)
    if any(str(job.get("key", "")).startswith(TARGET) for job in status.get("running", []) + status.get("queued", [])):
        raise ValueError("target already present at arming")
    if phase_started(log):
        raise ValueError("observer submitted while arming")
    snap, journal = stable_read(directory)
    checkpoint = snap["n"]
    cursor, _ = events_after(journal, checkpoint)
    if phase_started(log):
        raise ValueError("observer submitted while arming")
    with ARM.open("xb") as file:
        file.write(status_bytes)
        file.flush()
        os.fsync(file.fileno())
    baseline = cursor
    deadline = time.monotonic() + 28800
    seen = False
    with JOURNAL.open("xb", buffering=0) as evidence:
        while time.monotonic() < deadline:
            before = phase_started(log)
            snap, journal = stable_read(directory)
            after = phase_started(log)
            if capture_mode(snap["n"], cursor, before, after, seen) == "reanchor":
                checkpoint = snap["n"]
                cursor, _ = events_after(journal, checkpoint)
                baseline = cursor
                os.kill(OBSERVER, 0)
                os.kill(WRAPPER, 0)
                time.sleep(1.0)
                continue
            seen = True
            cursor, rows = events_after(journal, cursor)
            for item in rows:
                evidence.write((json.dumps(item, ensure_ascii=False, separators=(",", ":")) + "\n").encode())
            matches = []
            for row in rows:
                result = match_event(row["e"], observer["start"], wrapper["start"])
                if result:
                    matches.append((row, result))
            if len(matches) > 1:
                raise ValueError("duplicate target submissions")
            if matches:
                row, result = matches[0]
                if not phase_started(log):
                    raise ValueError("observer phase evidence disappeared")
                event = row["e"]
                raw = json.dumps(event, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode()
                os.fsync(evidence.fileno())
                value = {
                    "version": 1, "observer": observer, "wrapper": wrapper, "checkpoint": checkpoint,
                    "baselineSequence": baseline, "finalSequence": cursor,
                    "journalSha256": hashlib.sha256(JOURNAL.read_bytes()).hexdigest(),
                    "armSha256": hashlib.sha256(ARM.read_bytes()).hexdigest(), "phaseStart": START,
                    "jobId": result["jobId"], "ticket": result["ticket"], "key": result["key"], "lineage": result["lineage"],
                    "submit": {"sequence": row["n"], "event": event, "eventSha256": hashlib.sha256(raw).hexdigest()},
                }
                with RECEIPT.open("x", encoding="utf-8") as file:
                    json.dump(value, file, ensure_ascii=False, indent=2)
                    file.write("\n")
                    file.flush()
                    os.fsync(file.fileno())
                verify_receipt()
                print("recorded", value["jobId"], flush=True)
                return 0
            os.kill(OBSERVER, 0)
            os.kill(WRAPPER, 0)
            time.sleep(0.1)
    raise ValueError("observer custody deadline expired")


if __name__=="__main__":
    try:raise SystemExit(main())
    except (OSError,ValueError,KeyError,TypeError,json.JSONDecodeError,subprocess.SubprocessError) as error:
        print("REFUSED:",error,flush=True);raise SystemExit(2)

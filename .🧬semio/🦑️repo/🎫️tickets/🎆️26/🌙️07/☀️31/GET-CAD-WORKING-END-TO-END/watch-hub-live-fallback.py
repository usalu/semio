"""🛂️ Supervise one live-root Hub retry after the exact incumbent retires."""
import json,os,re,runpy,subprocess,time
from pathlib import Path

TICKET=Path(__file__).resolve().parent
PRIOR=runpy.run_path(str(TICKET/"watch-cad-hub-after-graph-handover.py"))
RUNNER=PRIOR["RUNNER"]
ROOT=RUNNER["ROOT"];OUT=RUNNER["OUTPUT"];PHASE,ORIGINAL=RUNNER["PHASES"][0]
FILE="🌎️hub/🧪️testing/🎛️run/🚪️acceptance/🧪️live.ts"
MARKER=json.loads((ROOT/"🌎️hub/🧪️testing/🎛️run/🧾️completion/🧬️schema/🔣️.json").read_text(encoding="utf-8"))["definitions"]["Protocol"]["const"]["completionMarker"]
LABEL="hub-live-root-fallback"
INCUMBENT="cad-managed-after-queue-timeout-2"
CHAIN=(89011,76100,89100,32544,32485)
COMMAND=("repo","test-file","--json","--lang=en","--",FILE)
ANSI=re.compile(r"\x1b\[[0-?]*[ -/]*[@-~]")
retry_decision=PRIOR["retry_decision"]

def valid_verdict(code,result,output):
    """✅️ Accept one local passing suite only after the actual CAD completion."""
    if code!=0 or not isinstance(result,dict) or result.get("version")!=1 or result.get("status")!="passed":return False
    counts=result.get("counts");rows=result.get("files")
    if counts!={"passed":1,"failed":0,"skipped":0,"notRun":0} or not isinstance(rows,list) or len(rows)!=1 or not isinstance(rows[0],dict):return False
    row=rows[0];passed=row.get("pass");failed=row.get("fail",0)
    if row.get("file")!=FILE or row.get("mode")!="suite" or row.get("table")!="hub-cad-acceptance" or row.get("suite")!="authenticated-cad" or row.get("status")!="passed" or type(passed) is not int or passed<1 or type(failed) is not int or failed!=0 or row.get("shared") or row.get("unverified") or row.get("ranOn"):return False
    return ANSI.sub("",output).splitlines().count(MARKER)==1

def admission_clear(value,now):
    """🛂️ Require a fresh clear warden and no known Hub admission."""
    if not isinstance(value,dict):return False
    host=value.get("host");warden=value.get("warden");evaluation=value.get("evaluation")
    if not all(isinstance(item,dict) for item in (host,warden,evaluation)):return False
    for item in (host,warden):
        stamp=item.get("atMs")
        if type(stamp) not in (int,float) or not 0<=now-stamp<15000:return False
    if warden.get("mode")!="enforce" or warden.get("hold") is not False or not RUNNER["CONFIRMED_ALIVE"](warden.get("pid")) or type(evaluation.get("headroomMegabytes")) not in (int,float) or evaluation["headroomMegabytes"]<=0:return False
    for key in ("grants","waiters"):
        rows=value.get(key)
        if not isinstance(rows,list):return False
        for row in rows:
            if not isinstance(row,dict) or not isinstance(row.get("label",""),str):return False
            if row.get("label","") in ("os-hub-ts:two-client-e2e","os-hub-ts:test-authenticated-cad","test-file authenticated-cad"):return False
    return True

def admission_decision(clear,expired,incumbent_live,decision):
    """⏳️ Wait for transient pressure but refuse changed ownership or expiry."""
    if expired or incumbent_live or decision!="retry":return "refuse"
    return "ready" if clear else "wait"

def ancestry():
    """🪪️ Capture the real process chain and creation identities via Repo."""
    source="const a=require('./🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🟦️.ts');console.log(JSON.stringify(a.systemAncestryV1(process.platform,89011,5)));"
    output=subprocess.run(["repo","tools","exec","--light","bun","--","-e",source],cwd=ROOT,capture_output=True,text=True,check=True,timeout=60).stdout
    rows=json.loads(output)
    if not isinstance(rows,list) or [row.get("pid") for row in rows]!=list(CHAIN) or any(not isinstance(row.get("started"),str) or not row["started"] for row in rows):raise ValueError("incumbent chain or birth identity changed")
    suffix="repo run os-hub-ts:two-client-e2e --configuration=release --lang=en -- sqlite long --testNamePattern=authenticated CAD root --reporter=verbose"
    if any(not isinstance(row.get("command"),str) or not row["command"].endswith(suffix) for row in rows[:3]) or not rows[3]["command"].endswith("/watch-hub-queue-timeout.py") or not rows[4]["command"].endswith("/watch-hub-queue-timeout.py"):raise ValueError("incumbent argv differs")
    return rows

def read_text(path):
    """📖️ Bound retained evidence before parsing it."""
    if path.stat().st_size>67108864:raise ValueError("evidence exceeds bound")
    return path.read_text(encoding="utf-8",errors="replace")

def final_graph_failure(text):
    """🔚️ Admit only a graph refusal as the final nonempty owned output line."""
    lines=[line for line in ANSI.sub("",text).splitlines() if line.strip()]
    return bool(lines and PRIOR["GRAPH_FAILURE"].fullmatch(lines[-1]))

def final_publication_stale(text,code):
    """🧾️ Admit the actual typed Nx stale refusal and only its bounded known epilogue."""
    protocol=json.loads((ROOT/"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧷️format-stamps/🧬️schema/🔣️.json").read_text(encoding="utf-8"))["$defs"]["Protocol"]["const"]
    if code not in (protocol["exitCode"],protocol["snapshotExitCode"]):return False
    lines=[line for line in ANSI.sub("",text).splitlines() if line.strip()]
    prefix=" NX   stale build.graph.publication-source-stale ";candidates=[]
    for index,line in enumerate(lines):
        if not line.startswith(prefix) or len(line)>16384:continue
        try:row=json.loads(line[len(prefix):])
        except (ValueError,TypeError):continue
        if isinstance(row,dict) and isinstance(row.get("manifest"),str) and re.fullmatch(r"[a-f0-9]{64}",row["manifest"]) and type(row.get("count")) is int and 0<row["count"]<=9007199254740991 and isinstance(row.get("files"),str):candidates.append((index,line))
    if not candidates:return False
    index,typed=candidates[-1];tail=lines[index+1:]
    if len(tail)>16:return False
    stale="Stale graph publication source manifest; restart required"
    summary=r"Stale graph publication source manifest; restart required \(run os-hub-ts:two-client-e2e --configuration=release --parallel=[1-9][0-9]* -- sqlite long --testNamePattern=authenticated CAD root --reporter=verbose\)"
    allowed=[r"Pass --verbose to see the stacktrace\.",r"\[units\] [0-9]+ restored local, [0-9]+ restored fleet, [0-9]+ compiled \([0-9]+ stored, [0-9]+ not shared\)",r"\[units\] [0-9]+ lokal wiederhergestellt, [0-9]+ aus der Flotte wiederhergestellt, [0-9]+ kompiliert \([0-9]+ gespeichert, [0-9]+ nicht geteilt\)",r"\[nx\] no failed task is named; the last [1-3] output lines of the run follow / Keine fehlgeschlagene Aufgabe ist benannt; es folgen die letzten [1-3] Ausgabezeilen des Laufs",summary]
    closed={stale,"The stamps moved again after the restart: run the command again.","Die Stempel wechselten nach dem Neustart erneut: den Befehl noch einmal ausführen."}
    if not any(line==stale or re.fullmatch(summary,line) for line in tail):return False
    return all(len(line)<=8192 and (line in closed or any(re.fullmatch(pattern,line) for pattern in allowed) or len(line)>=60 and typed.startswith(line)) for line in tail)

def owner_terminal_decision(history,text,stdout=""):
    """🧾️ Require the exact command and one terminal from the bound watcher."""
    start="Starting "+PHASE+": "+json.dumps(ORIGINAL,ensure_ascii=False)
    if [line for line in history.splitlines() if line.startswith("Starting "+PHASE+": ")]!=[start]:raise ValueError("incumbent command missing or duplicated")
    matches=re.findall(r"^hub-authenticated exit (-?[0-9]+)$",history,re.M)
    if len(matches)!=1:raise ValueError("one incumbent terminal required")
    if stdout.strip():return "refuse"
    text=ANSI.sub("",text)
    code=int(matches[0]);planning=final_graph_failure(text) or final_publication_stale(text,code)
    return retry_decision(False,code,planning,RUNNER["hub_result_passed"](text) or PRIOR["TEST_STARTED"].search(text) is not None)

def original_decision():
    """📚️ Read the retained incumbent output for its exact terminal verdict."""
    history=read_text(OUT/(INCUMBENT+"-watch.log"))
    stdout=read_text(OUT/(INCUMBENT+"-"+PHASE+".stdout.log"));stderr=read_text(OUT/(INCUMBENT+"-"+PHASE+".stderr.log"))
    return owner_terminal_decision(history,stderr,stdout)

def main():
    claim=OUT/(LABEL+".claim")
    try:
        with claim.open("x",encoding="utf-8") as record:record.write(str(os.getpid())+"\n")
        with (OUT/(LABEL+"-watch.log")).open("x",encoding="utf-8",buffering=1) as log:
            def say(value):print(value,file=log,flush=True)
            try:
                bound=ancestry();(OUT/(LABEL+"-incumbent.json")).write_text(json.dumps(bound,ensure_ascii=False,indent=2)+"\n",encoding="utf-8")
                say("Bound incumbent argv, parent chain and birth identities; waiting for all owners to retire")
                deadline=time.monotonic()+28800
                while time.monotonic()<deadline and any(RUNNER["ALIVE"](pid) for pid in CHAIN):time.sleep(5)
                if any(RUNNER["ALIVE"](pid) for pid in CHAIN):raise ValueError("incumbent chain has not retired")
                decision=original_decision();say("Incumbent decision: "+decision)
                if decision!="retry":return 3
                while time.monotonic()<deadline:
                    status=subprocess.run(["repo","capacity","status","--json","--lang=en"],cwd=ROOT,capture_output=True,text=True,check=True,timeout=60)
                    capacity=json.loads(status.stdout)
                    state=admission_decision(admission_clear(capacity,time.time()*1000),time.monotonic()>=deadline,any(RUNNER["ALIVE"](pid) for pid in CHAIN),original_decision())
                    if state=="ready":break
                    if state=="refuse":raise ValueError("incumbent or deadline changed while awaiting admission")
                    time.sleep(10)
                else:raise ValueError("fresh admission did not clear before deadline")
                census=subprocess.run(["repo","tools","exec","--light","bun","--",str(TICKET/"hub-live-process-census.ts")],cwd=ROOT,capture_output=True,text=True,check=True,timeout=60)
                sample=json.loads(census.stdout);now=time.time()*1000
                if sample.get("version")!=1 or type(sample.get("atMs")) not in (int,float) or not 0<=now-sample["atMs"]<15000 or sample.get("rows")!=[]:raise ValueError("local Hub argv census is occupied, stale or incomplete")
                status=subprocess.run(["repo","capacity","status","--json","--lang=en"],cwd=ROOT,capture_output=True,text=True,check=True,timeout=60)
                capacity=json.loads(status.stdout);(OUT/(LABEL+"-capacity.json")).write_text(status.stdout,encoding="utf-8");(OUT/(LABEL+"-census.json")).write_text(census.stdout,encoding="utf-8")
                if not admission_clear(capacity,time.time()*1000) or not 0<=time.time()*1000-sample["atMs"]<15000:raise ValueError("fresh capacity or census changed before dispatch")
                if any(RUNNER["ALIVE"](pid) for pid in CHAIN) or original_decision()!="retry":raise ValueError("incumbent changed before dispatch")
                env={**os.environ,"SEMIO_SOURCE_SNAPSHOT_MODE":"off","SEMIO_BUILD_MODE":"release","HUB_CAD_ROOT_E2E":"1"}
                say("Starting exact live-root suite: "+json.dumps(COMMAND,ensure_ascii=False))
                stdout=OUT/(LABEL+".stdout.log");stderr=OUT/(LABEL+".stderr.log")
                with stdout.open("x",encoding="utf-8") as out,stderr.open("x",encoding="utf-8") as err:
                    with subprocess.Popen(COMMAND,cwd=ROOT,env=env,stdout=out,stderr=err) as child:
                        try:code=child.wait(timeout=21600)
                        except subprocess.TimeoutExpired:
                            child.terminate()
                            try:child.wait(timeout=30)
                            except subprocess.TimeoutExpired:child.kill();child.wait()
                            say("Child timeout: direct stop requested; descendant retirement is unverified and the claim remains held")
                            code=124
                try:accepted=valid_verdict(code,json.loads(read_text(stdout)),read_text(stderr))
                except (ValueError,OSError):accepted=False
                say("Live-root exit %d; authenticated suite verdict %s"%(code,"passed" if accepted else "refused"))
                return 0 if accepted else 2
            except (OSError,ValueError,TypeError,KeyError,subprocess.SubprocessError) as error:
                say("REFUSED: "+str(error));return 2
    except OSError:return 2

if __name__=="__main__":raise SystemExit(main())

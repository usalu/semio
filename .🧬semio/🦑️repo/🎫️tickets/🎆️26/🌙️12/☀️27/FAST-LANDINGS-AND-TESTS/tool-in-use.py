#!/usr/bin/env python3
"""🧭️ tool-in-use.py [<rollback folder or stage name>] | --test: does a Mac use the `repo` tool that is on live? Read from published files only (`promoted.json`, `promotion-failure.json`, `promotion-memory.json`, `serving.json`, `waiters.json`, `activity.json`, `attest.json` of each Mac in the shared store), the hub's rollback folders (what landed when) and the hub's manifests (which files are promoted). No mesh call, no ssh, no `repo` command.

Without an argument: one line per Mac. "behind since" is the first landing of a promoted file after its last take-over; "own" is what the Mac itself publishes for it. A failure record stays until a take-over succeeds, so beside it stands how many landings are newer than it, and what the serving record says now. "waits for memory" comes from the memory record of a taking over that gave up (shown when it is newer than the last take-over); while a Mac that is behind has no such record, from its waiting requests of class `tooling` with the reason `swap` or `memory`. With a landing: who has taken over since; exit 0 when every counted Mac has, 3 otherwise, 2 when the landing cannot be found. Counted are the hub and the receivers; other origins are listed and not counted.

"Has it" is judged by time: the published take-over of the command kernel is later than the landing. It does not prove which text was captured: a landing that had not arrived at that Mac yet, or a file it held back, is not seen."""
import glob,json,os,sys,tempfile,time
HOME=os.path.expanduser("~/.local/share/semio");STORE="/Users/Shared/semio-store/v1/origins";REPO=os.path.abspath(__file__).rsplit(os.sep,6)[0]
COUNTED=["g1-server",*("g1-m"+n for n in "02 03 06 07 08 10 11 14 15 16 17 18 20 21 22".split())];STALE=180;TASK="/⌨command/🏃task/🟦.ts"

def read(path):
    """📄️ The JSON object of a file and what is wrong with it, if anything."""
    try:
        with open(path,encoding="utf8") as h:value=json.load(h)
    except FileNotFoundError:return None,"missing"
    except (OSError,ValueError):return None,"unreadable"
    return (value,None) if isinstance(value,dict) else (None,"unreadable")

def seconds(record,key):
    """⏱️ A millisecond field of a record as seconds, or nothing."""
    value=(record or {}).get(key)
    return value/1000 if type(value) is int and value>0 else None

def mac(store,name):
    """🖥️ What the published records of one Mac say: `took` the last take-over, `doubt` why it is not current, `own` its own behind-since, `failure`."""
    base=os.path.join(store,name);promoted,wrong=read(os.path.join(base,"promoted.json"))
    beats=[seconds(read(os.path.join(base,f))[0],"wallMs") for f in("activity.json","attest.json")];beat=max((b for b in beats if b),default=None)
    took,told=seconds(promoted,"promotedAtMs"),seconds(promoted,"updatedMs")
    if wrong:doubt="promoted.json "+wrong
    elif not took or not told or promoted.get("origin")!=name:doubt="promoted.json unreadable"
    elif not beat:doubt="no heartbeat"
    elif beat-told>STALE:doubt=f"record {span(beat-told)} older than the heartbeat"
    else:doubt=None
    failed,bad=read(os.path.join(base,"promotion-failure.json"))
    return {"name":name,"took":took,"doubt":doubt,"own":seconds(promoted,"behindSinceMs"),"beat":beat,"failure":None if bad=="missing" else "failure record unreadable" if bad else short(failed,took),"told":None if bad else seconds(failed,"updatedMs"),"serving":serving(base,name,beat),"gave_up":gave_up(base,name,took),"waits":waits(base,name,beat)}

def serving(base,name,beat):
    """🍽️ Why the Mac's fresh serving record says its tool is not the newest, in short, or nothing."""
    record=read(os.path.join(base,"serving.json"))[0];told=seconds(record,"updatedMs")
    if not told or record.get("origin")!=name or beat and beat-told>STALE:return None
    verdict=record.get("verdict") or {};said=str(verdict.get("en",""));reason=verdict.get("reason")
    if reason=="sealed":return None
    if reason=="previous":said=said.partition(" s (")[2].rpartition(")")[0]
    if not said:return None
    starts=[said.find(mark) for mark in("[capacity]","[warden]") if mark in said]
    if starts or any(word in said for word in("memory","Speicher")):return "waits for memory"+(": "+said[min(starts):].split(" (")[0][:90] if starts else "")
    return said[:120]

def gave_up(base,name,took):
    """🪫️ What the memory record says in one line, when it is newer than the last take-over, or nothing."""
    record=read(os.path.join(base,"promotion-memory.json"))[0];told=seconds(record,"updatedMs")
    if not told or record.get("origin")!=name or took and told<took:return None
    asked=record.get("megabytes")
    return f"waits for memory: gave up {clock(told)}, {asked if asked is not None else 'unreported'} MB asked, waited {record.get('seconds')} s"

def waits(base,name,beat):
    """⏳️ The longest waiting request of the taking over's class that the Mac's fresh waiting record shows as short of memory, or nothing."""
    record=read(os.path.join(base,"waiters.json"))[0];told=seconds(record,"atMs")
    if not told or record.get("origin")!=name or beat and beat-told>STALE:return None
    rows=[r for r in record.get("longest") or [] if isinstance(r,dict) and r.get("priority")=="tooling" and r.get("reason") in("swap","memory") and type(r.get("waitingSeconds")) is int]
    if not rows:return None
    row=max(rows,key=lambda r:r["waitingSeconds"])
    return f"waits for memory: tooling, {row.get('wantedMegabytes','?')} MB since {clock(told-row['waitingSeconds'])} ({row['reason']})"

def short(record,took):
    """✂️ A failure record in one line: when, the file and the reason as far as the record holds them."""
    lines=[l for l in record.get("lines",[]) if isinstance(l,str)];told=seconds(record,"updatedMs")
    hit=next((l.split("not promoted: ",1)[1] for l in lines if "not promoted: " in l),lines[-1] if lines else "no lines, exit "+str(record.get("code")))
    path,_,reason=hit.partition(" [implementation] ")
    if reason:hit="/".join(path.split("/")[-3:])+" "+reason.strip()+("" if reason.rstrip().endswith(".") else " [cut in the record]")
    return f"{clock(told)}{' (before the last take-over)' if told and took and told<took else ''}: {hit[:200]}"

def clock(at):
    """🕰️ Day and minute, local time."""
    return time.strftime("%d %H:%M",time.localtime(at)) if at else "?"

def span(length):
    """📏️ A duration in its two largest units."""
    m=int(max(length,0)//60)
    return f"{m//1440}d{m//60%24}h" if m>=1440 else f"{m//60}h{m%60:02}m" if m>=60 else f"{m}m"

def held(repo):
    """🔏️ The promoted files: every file of every kernel manifest of the hub, and those of the command kernel, whose take-over the Macs publish."""
    every,task=set(),set()
    for pointer in glob.glob(os.path.join(glob.escape(repo),"*cache","implementation","*","current.json")):
        current=read(pointer)[0];files={row["path"] for row in read(os.path.join(os.path.dirname(pointer),current["digest"]+".json"))[0]["files"]};every|=files
        if current["entry"].replace("\ufe0f","").endswith(TASK):task|=files
    if not every or not task:raise RuntimeError("the promoted manifests of the hub cannot be read")
    return every,task

def landing(folder):
    """🛬️ When a rollback folder says its stage landed, or nothing."""
    record=read(os.path.join(folder,"rollback.json"))[0]
    try:return time.mktime(time.strptime(record["at"],"%Y-%m-%d %H:%M:%S")),record
    except (TypeError,KeyError,ValueError):return None

def files(folder,record):
    """🗂️ What a landing touched: new and deleted files by its record, changed ones by the old texts kept beside it."""
    kept={os.path.relpath(os.path.join(d,f),folder) for d,_,names in os.walk(folder) for f in names if not f.startswith("._")}-{"rollback.json"}
    return kept|set(record.get("new",[]))|set(record.get("deleted",[]))

def landed(rows,home,every):
    """🛬️ The times of the landings of promoted files that are newer than the oldest take-over or failure record."""
    oldest=min((at for r in rows for at in(r["took"],r["told"]) if at),default=None);times=[]
    if oldest:
        for folder in glob.glob(os.path.join(glob.escape(home),"*-rollback-????-??-??")):
            found=landing(folder)
            if found and found[0]>oldest and files(folder,found[1])&every:times.append(found[0])
    return sorted(times)

def find(argument,home):
    """🔎️ The rollback folder meant by a path, a folder name or a stage name; the latest when a stage landed more than once."""
    names=[argument,os.path.join(home,argument)]+glob.glob(os.path.join(glob.escape(home),glob.escape(argument)+"-rollback-????-??-??"))
    found=[(landing(n)[0],n.rstrip("/"),landing(n)[1]) for n in names if landing(n)]
    return max(found,key=lambda x:x[:2]) if found else None

def table(rows,landings,now,write):
    """📋️ One line per Mac."""
    write(f"{'Mac':<10} {'last took over':<14} {'age':>6}  {'behind since':<12} {'own':<8}  note")
    for r in rows:
        took=r["took"];first=next((at for at in landings if took and at>took),None);since="?" if not took else clock(first) if first else "-"
        newer=[at for at in landings if r["told"] and at>r["told"]];old=f" [record of {clock(r['told'])}, older than {len(newer)} landing{'s' if len(newer)>1 else ''} of promoted files, first {clock(newer[0])}]" if newer else ""
        waiting=r["waits"] and not r["gave_up"] and (first or r["own"])
        notes=([] if r["name"] in COUNTED else ["not counted"+(f", heartbeat {span(now-r['beat'])} old" if r["beat"] else ", no heartbeat")])+(["NOT KNOWN: "+r["doubt"]] if r["doubt"] else [])+(["FAILED "+r["failure"]+old] if r["failure"] else [])+([r["gave_up"]] if r["gave_up"] else [r["waits"]] if waiting else [])+(["SERVING NOW: "+r["serving"]] if r["serving"] and not((waiting or r["gave_up"]) and r["serving"].startswith("waits for memory")) else [])
        write(f"{r['name']:<10} {clock(took) if took else '?':<14} {span(now-took) if took else '?':>6}  {since:<12} {clock(r['own']) if r['own'] else '-':<8}  {' | '.join(notes)}".rstrip())

def judge(argument,rows,home,every,task,write):
    """⚖️ Whether every counted Mac has taken over since a landing: exit 0, else 3."""
    found=find(argument,home)
    if not found:write("no rollback folder with a readable rollback.json for "+argument);return 2
    at,folder,record=found;touched=files(folder,record);promoted=touched&every;name=os.path.basename(folder)
    write(f"{name}: landed {clock(at)}, {len(touched)} files, {len(promoted)} of them promoted")
    if not touched:write("the landing names no file: not known");return 3
    if not promoted:write("no promoted file: nothing to take over");return 0
    if not promoted&task:write("none of them is in the command kernel, whose take-over alone is published: a Mac may show 'has not' though it needs nothing")
    missing=0
    for r in rows:
        state="not known ("+r["doubt"]+")" if r["doubt"] else f"has it (took over {clock(r['took'])})" if r["took"]>at else f"has not (last {clock(r['took'])})"
        counted=r["name"] in COUNTED;missing+=counted and not state.startswith("has it");write(f"{r['name']:<10} {state}{'' if counted else '  [not counted]'}")
    write(f"{len([r for r in rows if r['name'] in COUNTED])-missing} of {len([r for r in rows if r['name'] in COUNTED])} counted Macs have taken over")
    return 3 if missing else 0

def run(arguments,store=STORE,home=HOME,repo=REPO,now=None,write=print):
    """🚀️ The table, or the judgement of one landing."""
    now=now or time.time();every,task=held(repo)
    rows=[mac(store,n) for n in sorted({n for n in os.listdir(store) if n.startswith("g1-")}|set(COUNTED))]
    if arguments:return judge(arguments[0],rows,home,every,task,write)
    table(rows,landed(rows,home,every),now,write);return 0

def test():
    """🧪️ Made-up records in a temporary folder."""
    with tempfile.TemporaryDirectory() as d:
        store,home,repo=d+"/store",d+"/home",d+"/repo";at=time.mktime((2026,12,31,12,0,0,0,0,-1));ms=lambda s:int(s*1000);now=at+3600
        def put(path,value):
            os.makedirs(os.path.dirname(path),exist_ok=True)
            with open(path,"w",encoding="utf8") as h:h.write(value if isinstance(value,str) else json.dumps(value,ensure_ascii=False))
        def records(name,took,told=now,beat=now):
            if took:put(f"{store}/{name}/promoted.json",{"version":1,"origin":name,"updatedMs":ms(told),"promotedAtMs":ms(took),"behindSinceMs":None})
            if beat:put(f"{store}/{name}/activity.json",{"wallMs":ms(beat)})
        kernel=repo+"/⚡️cache/implementation/k/"
        put(kernel+"current.json",{"entry":"x/⌨️command/🏃️task/🟦️.ts","digest":"d"});put(kernel+"d.json",{"files":[{"path":"tool/a.ts"},{"path":"tool/b.ts"}]})
        def landed(stage,when,new=(),kept=()):
            folder=f"{home}/{stage}-rollback-2026-12-31";put(folder+"/rollback.json",{"at":time.strftime("%Y-%m-%d %H:%M:%S",time.localtime(when)),"new":list(new),"deleted":[]})
            for k in kept:put(folder+"/"+k,"old")
        landed("docs-stage",at-1800,new=["notes/x.md"]);landed("tool-stage",at,kept=["tool/a.ts"]);landed("later-stage",at+600,new=["tool/b.ts"])
        for n in COUNTED:records(n,at+900)
        out=[];go=lambda *a:(out.clear(),run(list(a),store,home,repo,now,out.append))[1];line=lambda n:next(l for l in out if l.startswith(n+" "))
        assert go("tool-stage")==0 and "16 of 16" in out[-1],out;assert go(f"{home}/later-stage-rollback-2026-12-31")==0
        records("g1-m11",at-3600);put(f"{store}/g1-m11/promotion-failure.json",{"updatedMs":ms(at+100),"code":1,"lines":["x","[implementation] The live tree is not promoted: p/q/r/s.ts:3:1 [implementation] The module ../ is gone."]})
        os.remove(f"{store}/g1-m02/promoted.json");put(f"{store}/g1-m03/promoted.json","{half");records("g1-m06",at+900,told=now-600);records("g1-m07",at+900);os.remove(f"{store}/g1-m07/activity.json");records("g1-m09",None)
        assert go("tool-stage")==3 and "has not" in line("g1-m11") and "missing" in line("g1-m02") and "unreadable" in line("g1-m03"),out
        assert "older than the heartbeat" in line("g1-m06") and "no heartbeat" in line("g1-m07") and "not counted" in line("g1-m09") and "has it" in line("g1-m08") and "11 of 16" in out[-1],out
        assert go("docs-stage")==0 and "nothing to take over" in out[-1];assert go("no-such-stage")==2
        assert go()==0 and clock(at) in line("g1-m11") and "q/r/s.ts:3:1 The module ../ is gone." in line("g1-m11") and "NOT KNOWN" in line("g1-m02"),out
        records("g1-m11",at+300);assert go()==0 and clock(at+600) in line("g1-m11") and "before the last take-over" in line("g1-m11"),out
        assert "older than 1 landing of promoted files, first "+clock(at+600) in line("g1-m11"),out
        put(f"{store}/g1-m11/promotion-failure.json",{"updatedMs":ms(at+700),"code":1,"lines":["boom"]})
        def says(name,reason,en,told=now):put(f"{store}/{name}/serving.json",{"origin":name,"updatedMs":ms(told),"verdict":{"reason":reason,"en":en}})
        says("g1-m11","previous","ready, serving the last good implementation (state ab) while a newer one is promoted, behind for 9 s (waited / [warden] command waits: host memory is critical (swapping); nothing)")
        says("g1-m08","previous","ready, serving (state ab), behind for 9 s");says("g1-m10","sealed","ready");says("g1-m14","promotion-failed","not serving: parse error in a.ts");says("g1-m15","promotion-failed","old words",now-600)
        assert go()==0 and "older than" not in line("g1-m11") and "SERVING NOW: waits for memory: [warden] command waits: host memory is critical" in line("g1-m11"),out
        assert all("SERVING" not in line(n) for n in("g1-m08","g1-m10","g1-m15")) and "SERVING NOW: not serving: parse error" in line("g1-m14"),out
        row={"priority":"tooling","reason":"swap","waitingSeconds":600,"wantedMegabytes":256}
        def queue(name,*rows,told=now):put(f"{store}/{name}/waiters.json",{"origin":name,"atMs":ms(told),"longest":list(rows)})
        records("g1-m16",at-60);records("g1-m17",at-60);queue("g1-m16",{**row,"waitingSeconds":60},row);queue("g1-m17",{**row,"priority":"batch"},{**row,"reason":"queue-order"});queue("g1-m18",row);queue("g1-m20",row,told=now-600)
        assert go()==0 and "waits for memory: tooling, 256 MB since "+clock(now-600)+" (swap)" in line("g1-m16"),out
        assert all("waits for memory" not in line(n) for n in("g1-m17","g1-m18","g1-m20")),out
        def gave(told):put(f"{store}/g1-m11/promotion-memory.json",{"origin":"g1-m11","updatedMs":ms(told),"megabytes":863,"seconds":412,"lines":[]})
        queue("g1-m11",row);gave(at+700)
        assert go()==0 and "waits for memory: gave up "+clock(at+700)+", 863 MB asked, waited 412 s" in line("g1-m11") and "256 MB since" not in line("g1-m11"),out
        gave(at-60);assert go()==0 and "gave up" not in line("g1-m11"),out
        assert go("tool-stage")==3 and "has it" in line("g1-m11") and go("later-stage")==3 and "has not" in line("g1-m11")
    print("passes");return 0

if __name__=="__main__":sys.exit(test() if sys.argv[1:]==["--test"] else run(sys.argv[1:]) if len(sys.argv)<3 else __doc__)

#!/usr/bin/env python3
"""🐍️ Independent oracle of the shared worktree resilience rules. It shares no code with `../🟦️.ts`: it reads the same language-agnostic fixture, recomputes the restart jitter with hashlib, the import closure with `re` and `os`, the text catalogue verdicts, the snapshot retention order and the log tail, and validates the fixture with the third-party `jsonschema` library when it is installed.
usage: 🐍️.py            exit 0 when every vector agrees, 1 on any mismatch
Python 3.9 compatible (no match statements)."""
import hashlib,json,os,re,sys,tempfile
HERE=os.path.dirname(os.path.abspath(__file__))
FIXTURE=json.load(open(os.path.join(HERE,"🧫️fixtures","🔣️.json"),encoding="utf8"))
SCHEMA=json.load(open(os.path.join(HERE,"..","🧬️schema","🔣️.json"),encoding="utf8"))
failures=[]

def check(ok,message):
    if not ok: failures.append(message)

def jitter(origin,digest,span):
    if span<=0: return 0
    return int.from_bytes(hashlib.sha256((origin+"\0"+digest).encode("utf-8")).digest()[:4],"big")%span

SPECIFIER=re.compile(r"\bfrom\s*[\"']([^\"']+)[\"']|\bimport\s*\(\s*[\"']([^\"']+)[\"']|\bimport\s*[\"']([^\"']+)[\"']")

def closure(root,entries):
    own=set(entries); seen=set(); extra=[]; queue=[os.path.normpath(os.path.join(root,*e.split("/"))) for e in entries]
    while queue:
        file=queue.pop(0)
        if file in seen: continue
        seen.add(file)
        rel=os.path.relpath(file,root).replace(os.sep,"/")
        if rel not in own: extra.append(rel)
        if not file.endswith((".ts",".js",".mjs")): continue
        text=open(file,encoding="utf8").read()
        for match in SPECIFIER.finditer(text):
            name=match.group(1) or match.group(2) or match.group(3)
            if not name.startswith("."): continue
            target=os.path.normpath(os.path.join(os.path.dirname(file),name))
            if target not in seen and os.path.isfile(target): queue.append(target)
    return sorted(extra,key=lambda p:p.encode("utf-8"))

STATIC=re.compile(r"^[ \t]*(?:import|export)(?:\s+(?!type\b)|\s*(?=[{*]))[^\"';]*?\bfrom\s*[\"']([^\"']+)[\"']|^[ \t]*import\s*[\"']([^\"']+)[\"']",re.M)

def reads(text,extensions):
    found=[]; at=0
    while True:
        at=text.find("new",at)
        if at<0: return found
        match=re.compile(r"new\s+URL\(\s*([\"'])(\.{1,2}/[^\"'`$]+)\1\s*[,)]").match(text,at)
        if match and (at==0 or not (text[at-1].isalnum() or text[at-1]=="_")) and any(match.group(2).endswith(e) for e in extensions): found.append(match.group(2))
        at+=3

def role_closure(root,entries,extensions):
    cache={}
    def rel_of(path): return os.path.relpath(path,root).replace(os.sep,"/")
    def scan(file):
        if file in cache: return cache[file]
        if not os.path.isfile(file):
            cache[file]=None; return None
        required=set(); readset=set(); optional=set()
        if file.endswith((".ts",".js",".mjs")):
            text=open(file,encoding="utf8").read()
            text=re.sub(r"^[ \t]*//.*$","",re.sub(r"^[ \t]*/\*[\s\S]*?\*/","",text,flags=re.M),flags=re.M)
            here=os.path.dirname(file)
            def target(name): return os.path.normpath(os.path.join(here,name))
            required=set(target(m.group(1) or m.group(2)) for m in STATIC.finditer(text) if (m.group(1) or m.group(2)).startswith("."))
            readset=set(target(name) for name in reads(text,extensions))
            optional=set(target(m.group(1) or m.group(2) or m.group(3)) for m in SPECIFIER.finditer(text) if (m.group(1) or m.group(2) or m.group(3)).startswith("."))
        cache[file]=(required,readset,optional)
        return cache[file]
    def skipped(path): return "🧪️tests" in rel_of(path).split("/")
    needed=[]; seen=set(); holes=[]; queue=[(os.path.normpath(os.path.join(root,*e.split("/"))),"") for e in entries]; index=0
    while index<len(queue):
        file,source=queue[index]; index+=1
        if file in seen: continue
        found=scan(file)
        if found is None:
            holes.append({"kind":"import","path":source,"target":rel_of(file)}); continue
        seen.add(file); needed.append(file)
        required,readset,optional=found
        for other in required|readset:
            if other in seen or skipped(other): continue
            if scan(other) is not None: queue.append((other,rel_of(file)))
            else: holes.append({"kind":"import" if other in required else "read","path":rel_of(file),"target":rel_of(other)})
    carried=set(needed); more=list(needed); index=0
    while index<len(more):
        found=scan(more[index]); index+=1
        for other in found[0]|found[1]|found[2]:
            if other in carried or skipped(other) or scan(other) is None: continue
            carried.add(other); more.append(other)
    key=lambda value: value.encode("utf-8")
    return {"files":sorted((rel_of(f) for f in carried),key=key),"holes":sorted(holes,key=lambda hole:(key(hole["path"]),key(hole["target"])))}

def problem(catalogue):
    if not isinstance(catalogue,dict): return "catalogue must be an object"
    languages=catalogue.get("languages"); messages=catalogue.get("messages")
    if not isinstance(languages,list) or not languages or any((not isinstance(x,str)) or x=="" for x in languages): return "languages must be a non-empty list of names"
    if len(set(languages))!=len(languages): return "languages must be unique"
    if not isinstance(messages,dict): return "messages must be an object"
    for key,message in messages.items():
        if not isinstance(message,dict): return "message %s must be an object"%key
        if len(message)!=len(languages) or any(l not in message for l in languages): return "message %s must have exactly the languages %s"%(key,",".join(languages))
        reference=None
        for language in languages:
            text=message[language]
            if not isinstance(text,str) or text=="": return "message %s has no text in %s"%(key,language)
            names=",".join(sorted(set(re.findall(r"\{([a-z0-9]+)\}",text))))
            if reference is None: reference=names
            elif reference!=names: return "message %s differs in its placeholders between the languages"%key
    return None

for case in FIXTURE["jitter"]:
    check(jitter(case["originId"],case["digest"],case["span"])==case["expected"],"jitter "+case["originId"])
    check(case["span"]<=0 or 0<=case["expected"]<case["span"],"jitter bound "+case["originId"])

for case in FIXTURE["closure"]:
    with tempfile.TemporaryDirectory() as workspace:
        for file in case["files"]:
            full=os.path.join(workspace,*file["path"].split("/"))
            os.makedirs(os.path.dirname(full),exist_ok=True)
            open(full,"w",encoding="utf8").write(file["text"])
        check(closure(os.path.join(workspace,"mod"),case["entries"])==case["expected"],"closure "+case["name"])

for case in FIXTURE["roleClosure"]:
    with tempfile.TemporaryDirectory() as workspace:
        for file in case["files"]:
            full=os.path.join(workspace,*file["path"].split("/"))
            os.makedirs(os.path.dirname(full),exist_ok=True)
            open(full,"w",encoding="utf8").write(file["text"])
        check(role_closure(workspace,case["entries"],case["extensions"])==case["expected"],"role closure "+case["name"])

for case in FIXTURE["texts"]:
    check(problem(case["catalogue"])==case["error"],"texts "+case["name"])

for case in FIXTURE["prune"]:
    order=sorted(case["created"].items(),key=lambda item:(-item[1],item[0]))
    check([key for key,_ in order[:case["keep"]]]==case["kept"],"prune "+case["name"])

for case in FIXTURE["rotate"]:
    data=case["text"].encode("utf-8"); rotated=len(data)>case["maxBytes"]
    check(rotated==case["rotated"],"rotate flag "+case["name"])
    check((data[-case["keepBytes"]:].decode("utf-8","replace") if rotated else "")==case["tail"],"rotate tail "+case["name"])

for case in FIXTURE["store"]:
    expected=[{"path":f["path"],"bytes":len(f["text"].encode("utf-8")),"sha256":hashlib.sha256(f["text"].encode("utf-8")).hexdigest(),"executable":f["executable"]} for f in sorted(case["files"],key=lambda item:item["path"].encode("utf-8"))]
    check(expected==case["expected"],"store "+case["name"])

for case in FIXTURE["intakeProgress"]:
    check(len(range(0,case["bytes"],1 << 20))==case["observations"],"intake progress "+str(case["bytes"]))

for case in FIXTURE["materialisationProgress"]:
    times=[0]+case["completionMs"]
    if case["stallMs"] is not None:
        times.append(case["stallMs"])
    expired=any(end-start>=case["deadlineMs"] for start,end in zip(times,times[1:]))
    check(("stalled" if expired else "done")==case["status"],"materialisation progress "+case["name"])

for case in FIXTURE["publicationProgress"]:
    limit=case["files"] if case["abortAfter"] is None else min(case["abortAfter"],case["files"])
    aborted=case["abortAfter"] is not None and case["abortAfter"]<=case["files"]
    outcome=(False,"aborted") if aborted else (False,"present") if case["present"] else (True,None)
    check((case["published"],case["reason"],case["beats"],case["leftovers"])==(outcome[0],outcome[1],limit,0),"publication progress "+case["name"])

from collections import Counter

BLOCKED_REASONS=set(SCHEMA["definitions"]["BlockedReasons"]["const"])
for case in FIXTURE["blocked"]:
    totals=Counter()
    reasons=Counter()
    last={}
    native_codes=Counter()
    operations=Counter()
    native_kinds=SCHEMA["definitions"]["TargetSharingKinds"]["const"]
    operation_kinds=SCHEMA["definitions"]["TargetSharingOperationKinds"]["const"]
    for key,message,now,native_code,operation in case["events"]:
        kind=key.partition(":")[0]
        totals[kind]+=1
        last[kind]=now
        if kind=="blocked":
            reason=message.lower()
            detail="blocked-"+(reason if reason in BLOCKED_REASONS else "other")
            reasons[detail]+=1
            last[detail]=now
            if detail=="blocked-sharing-violation" and native_code is not None:
                native_kind=native_kinds[native_code]
                native_codes[native_kind]+=1
                last[native_kind]=now
                if operation is not None:
                    operation_kind=operation_kinds[operation]
                    operations[operation_kind]+=1
                    last[operation_kind]=now
    def ranked(counts):
        return [{"kind":kind,"count":counts[kind],"lastMs":last[kind]} for kind in sorted(counts,key=lambda kind:(-last[kind],kind))]
    summary=ranked(totals)[:case["limit"]]
    details=ranked(reasons)[:case["limit"]-len(summary)]
    supplemental=(ranked(native_codes)+ranked(operations))[:case["limit"]-len(summary)-len(details)]
    check(summary==case["totals"] and summary+details+supplemental==case["results"],"blocked "+case["name"])

for case in FIXTURE["storeDeadlines"]:
    policy=SCHEMA["definitions"]["StoreDeadlinePolicy"]["const"]
    check(min(policy["maxMs"],policy["baseMs"]*policy["factor"]**min(case["overruns"],32))==case["deadlineMs"],"store deadline "+case["name"])

for case in FIXTURE["healthPulse"]:
    last=case["last"]
    want=None if case["wallMs"]-last["wallMs"]<case["minimum"] else {"wallMs":case["wallMs"],"sweep":{"state":"verifying","phase":case["phase"],"sinceMs":last.get("sweep",{}).get("sinceMs",last["wallMs"])}}
    check(want==case["want"],"health pulse "+case["name"])

try:
    import jsonschema
    validator=jsonschema.Draft7Validator({"$ref":"#/definitions/Fixture","definitions":SCHEMA["definitions"]})
    for error in validator.iter_errors(FIXTURE): check(False,"schema: "+error.message[:200])
except ImportError:
    pass

if failures:
    print("\n".join(failures)); sys.exit(1)
print("ok: %d jitter, %d closure, %d role closure, %d texts, %d prune, %d rotate, %d store, %d blocked, %d intake progress vectors"%(len(FIXTURE["jitter"]),len(FIXTURE["closure"]),len(FIXTURE["roleClosure"]),len(FIXTURE["texts"]),len(FIXTURE["prune"]),len(FIXTURE["rotate"]),len(FIXTURE["store"]),len(FIXTURE["blocked"]),len(FIXTURE["intakeProgress"])))

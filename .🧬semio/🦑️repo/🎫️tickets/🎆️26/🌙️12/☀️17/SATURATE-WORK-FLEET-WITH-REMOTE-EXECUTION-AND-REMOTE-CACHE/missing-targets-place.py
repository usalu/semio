"""🧭️ Reads each missing target of `missing-targets-scan.py` from the machine that wrote the importer and, with `place`, creates the proven new ones: present there, changed since 21 December, never deleted in a journal, unknown to the git history and its ignore rules, absent here. Everything else is listed as doubtful. Never overwrites. With `EVERYWHERE=1`, or when the writer may not be read, every readable machine is asked. Usage: missing-targets-place.py <scan.jsonl> <report.json> [place]."""
import base64,hashlib,json,os,subprocess,sys,concurrent.futures
os.chdir("/Users/ueli/Documents/semio")
OFF={"g1-m03","g1-m04","g1-m05","g1-m06","g1-m10","g1-m13","g1-m19","g1-server","-"}
everywhere=os.environ.get("EVERYWHERE")=="1"; READABLE=["g1-m"+n for n in "01 02 07 08 11 14 15 16 17 18 20 21 22".split()]
rows=[json.loads(line) for line in open(sys.argv[1])]; wanted={}
for row in rows:
    if "…" not in row["missing"] and "<" not in row["missing"]:
        for origin in ([row["origin"]] if row["origin"] not in OFF and not everywhere else READABLE): wanted.setdefault(origin,{})[row["missing"]]=row
def call(origin,paths):
    try: out=subprocess.run(["repo","fleet","mesh","call",origin,"read","--language=en","--input="+json.dumps({"paths":paths},ensure_ascii=False)],capture_output=True,text=True,timeout=110).stdout
    except subprocess.TimeoutExpired: return None
    try: return json.JSONDecoder().raw_decode(out[out.index("{"):])[0]["result"]
    except (ValueError,KeyError): return None
def fetch(origin):
    todo=list(wanted[origin]); got={}
    while todo:
        batch,todo=todo[:24],todo[24:]; result=call(origin,batch) or call(origin,batch)
        if result is None: got.update({path:{"error":"no answer"} for path in batch}); continue
        got.update({row["path"]:row for row in result["rows"]}); todo+=[item if isinstance(item,str) else item["path"] for item in result.get("rest") or []]
    return origin,got
def history(path): return bool(subprocess.run(["git","log","--all","--format=%h","-1","--",path],capture_output=True,text=True).stdout.strip())
report={"placed":[],"proven":[],"doubtful":[],"absent":[]}
with concurrent.futures.ThreadPoolExecutor(4) as pool:
    for origin,got in pool.map(fetch,sorted(wanted)):
        for path,row in wanted[origin].items():
            answer=got.get(path,{"error":"no answer"}); entry={"origin":origin,"path":path,"importer":row["file"]}
            if os.path.lexists(path) and any(x["path"]==path for x in report["placed"]): continue
            if "base64" not in answer: report["absent"].append({**entry,"why":str(answer.get("error"))[:60]}); continue
            body=base64.b64decode(answer["base64"]); assert hashlib.sha256(body).hexdigest()==answer["sha256"]
            why="deleted in a journal" if row["deleted"] else "ignored by git" if not subprocess.run(["git","check-ignore","-q","--",path]).returncode else "in the git history" if history(path) else "older than 21 December" if answer["mtimeMs"]<1797807600000 else "exists here now" if os.path.lexists(path) else None
            entry["sha256"]=answer["sha256"]
            if why: report["doubtful"].append({**entry,"why":why}); continue
            if sys.argv[3:]==["place"]:
                os.makedirs(os.path.dirname(path),exist_ok=True)
                with open(path,"xb") as handle: handle.write(body)
                report["placed"].append(entry)
            else: report["proven"].append(entry)
json.dump(report,open(sys.argv[2],"w"),ensure_ascii=False,indent=1)
print({key:len(value) for key,value in report.items()})

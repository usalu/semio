"""📥️ Places files that a worker holds and this machine never received. Usage: place-held-files.py <root> <scan.jsonl> <report.jsonl> [origin...]. For every missing import target of the scan it reads the target's folder on the machine that wrote the importing file and creates only files that do not exist here; a path any journal ever deleted is left out. Content is checked by sha256."""
import base64,glob,hashlib,json,os,subprocess,sys,concurrent.futures as pool
root,scan,report=sys.argv[1:4]; only=set(sys.argv[4:]); held={"g1-m03","g1-m04","g1-m05","g1-m06","g1-m10","g1-m13","g1-server"}
skip=("\\u","🪺️nest","🤖️generated","/x.ts","/x.json","/a.ts","/b.ts","data.json","📚️library","node_modules")
want={}
for line in open(scan):
    row=json.loads(line); path=row["missing"]
    if row["origin"] in held or (only and row["origin"] not in only) or any(part in path for part in skip) or path.endswith("/x"): continue
    want.setdefault(row["origin"],set()).add(os.path.dirname(path) if not os.path.isdir(os.path.join(root,os.path.dirname(path))) else path)
def call(origin,verb,arg):
    out=subprocess.run(["repo","fleet","mesh","call",origin,verb,"--language=en","--input="+json.dumps(arg,ensure_ascii=False)],capture_output=True,text=True,timeout=150,cwd=root).stdout
    return json.JSONDecoder().raw_decode(out[out.find("{"):])[0]["result"]
gone=set()
for segment in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    for line in open(segment,errors="replace"):
        if '"delete"' not in line: continue
        try: event=json.loads(line)
        except ValueError: continue
        if event.get("operation")=="delete": gone.add(event.get("path"))
def origin_work(item):
    origin,targets=item; rows=[]; files=[t for t in targets if "." in os.path.basename(t) and not os.path.isdir(os.path.join(root,t))]; todo=[t for t in targets if t not in files]
    try:
        while todo:
            answer=call(origin,"listing",{"dirs":todo[:20]}); todo=todo[20:]
            for listed in answer["rows"]:
                for entry in listed.get("entries",[]): (todo if entry[1]=="d" else files).append(listed["dir"]+"/"+entry[0])
        files=[f for f in dict.fromkeys(files) if not os.path.lexists(os.path.join(root,f)) and not f.endswith(".DS_Store")]
        for at in range(0,len(files),6):
            for row in call(origin,"read",{"paths":files[at:at+6]})["rows"]:
                path=row["path"]
                if "base64" not in row: rows.append({"origin":origin,"path":path,"state":row.get("error","unread")}); continue
                body=base64.b64decode(row["base64"]); assert hashlib.sha256(body).hexdigest()==row["sha256"]
                if path in gone: rows.append({"origin":origin,"path":path,"state":"deleted-before"}); continue
                full=os.path.join(root,path)
                if len(full)>1000 or os.path.lexists(full): rows.append({"origin":origin,"path":path,"state":"exists"}); continue
                os.makedirs(os.path.dirname(full),exist_ok=True)
                with open(full,"xb") as out: out.write(body)
                rows.append({"origin":origin,"path":path,"state":"placed","sha256":row["sha256"],"bytes":len(body)})
    except Exception as fault: rows.append({"origin":origin,"path":None,"state":"failed: "+type(fault).__name__+" "+str(fault)[:150]})
    return rows
with pool.ThreadPoolExecutor(3) as workers, open(report,"a") as out:
    for rows in workers.map(origin_work,want.items()):
        for row in rows: out.write(json.dumps(row,ensure_ascii=False)+"\n")
        out.flush(); print({state:sum(r["state"]==state for r in rows) for state in {r["state"] for r in rows}},rows[0]["origin"] if rows else "-",flush=True)

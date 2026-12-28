"""Asks machines with the read-only gate verb `read` for exactly the paths of a stage, one call at a time, and compares with the stage's bytes. Arguments: stage name, output JSON file, machines. An answer row that carries no checksum and is not `missing` counts as unknown, never as absent."""
import hashlib,json,os,subprocess,sys,time
root="/Users/ueli/Documents/semio/";stage=os.path.expanduser("~/.local/share/semio/")+sys.argv[1]+"/";paths=sorted(json.load(open(stage+"stage.json"))["bases"]);mine={p:hashlib.sha256(open(stage+"tree/"+p,"rb").read()).hexdigest() for p in paths};result={}
def ask(origin,part):
    for attempt in range(3):
        try:
            text=subprocess.run(["repo","fleet","mesh","call",origin,"read","--input=-","--json","--language=en"],input=json.dumps({"paths":part},ensure_ascii=False).encode(),capture_output=True,cwd=root,timeout=120,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"}).stdout.decode(errors="replace")
            rows=json.loads(text[text.index("{"):])["result"]["rows"]
            if len(rows)==len(part): return rows
        except Exception: pass
        time.sleep(3)
    return None
for origin in sys.argv[3:]:
    count={"missing":0,"same":0,"other":[],"unknown":[]}
    for i in range(0,len(paths),142):
        part=paths[i:i+142];rows=ask(origin,part)
        if rows is None: count["unknown"]+=part;continue
        for path,row in zip(part,rows):
            if row.get("sha256")==mine[path]: count["same"]+=1
            elif row.get("sha256"): count["other"].append({"path":path,"sha256":row["sha256"],"mtimeMs":row.get("mtimeMs")})
            elif row.get("error")=="missing": count["missing"]+=1
            else: count["unknown"].append(path)
    result[origin]=count;print(time.strftime("%H:%M:%S"),origin,"missing",count["missing"],"same",count["same"],"other",len(count["other"]),"unknown",len(count["unknown"]),flush=True)
json.dump(result,open(sys.argv[2],"w",encoding="utf-8"),ensure_ascii=False,indent=1)

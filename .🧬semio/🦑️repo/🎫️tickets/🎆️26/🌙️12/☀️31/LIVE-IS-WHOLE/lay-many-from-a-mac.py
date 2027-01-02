"""📥️ Lays many new files of one Mac as a stage, byte for byte, twenty to a call, asking again up to three times for what did not come; names what could not be read and leaves it out. Refuses any path live has. Writes sum and time of each beside the stage's papers (rows.json). Lands nothing. Usage, from the checkout root: python3 -I lay-many-from-a-mac.py <name of the stage> <g1-mXX> <title> <JSON list of paths>"""
import base64,hashlib,json,os,shutil,subprocess,sys,time
n,m,title=sys.argv[1:4];P=json.load(open(sys.argv[4],encoding="utf8"));T=os.path.expanduser("~/.local/share/semio/")+n+"/"
if os.path.exists(T):sys.exit("the stage exists")
have=[p for p in P if os.path.lexists(p)];[print("live has it:",p) for p in have];todo=[p for p in P if p not in have];rows=[];shape=True
for size in(20,5,1):
    left=[]
    for i in range(0,len(todo),size):
        part=todo[i:i+size]
        try:got=json.loads(subprocess.run(["repo","fleet","mesh","call",m,"read","--json","--language=en","--input="+json.dumps({"paths":part},ensure_ascii=False)],capture_output=True,text=True,timeout=60).stdout)["result"]["rows"]
        except Exception as x:left+=part;print("no answer",type(x).__name__,len(part),flush=True);continue
        if shape and got:print({k:(v[:30] if isinstance(v,str) else v) for k,v in got[0].items()});shape=False
        seen=set()
        for r in got:
            b64=r.get("content") or r.get("base64") or r.get("bytes64")
            if b64 is None:continue
            b=base64.b64decode(b64);s=hashlib.sha256(b).hexdigest()
            if r.get("sha256") not in(None,s):continue
            p=r["path"];os.makedirs(os.path.dirname(T+"tree/"+p),exist_ok=True);open(T+"tree/"+p,"wb").write(b);rows.append({"path":p,"machine":m,"sha256":s,"bytes":len(b),"at":time.strftime("%T")});seen.add(p)
        left+=[p for p in part if p not in seen]
    todo=left
    if not todo:break
json.dump({"version":1,"id":n.removesuffix("-stage"),"lane":"agent","title":title,"after":[],"deletes":[],"bases":{r["path"]:None for r in rows}},open(T+"stage.json","w",encoding="utf8"),ensure_ascii=False);json.dump(rows,open(T+"rows.json","w",encoding="utf8"),ensure_ascii=False,indent=0)
print(time.strftime("%T"),len(rows),"laid,",sum(r["bytes"] for r in rows),"bytes; not read:",len(todo));[print("  ",p[-110:]) for p in todo]
if todo:sys.exit("NOT WHOLE: "+str(len(todo))+" files gave no content; this stage must not be used as it is")

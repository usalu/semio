"""🕵️ What g1-m03 wrote after the list of waiting files of 14:13 was made: walks the folders given there with the mesh verb `listing` (names, sizes, times), keeps files written since 31.12 14:00 (the five rows of the list whose text is not in the store are asked too), reads their checksums and texts with the allowed mesh read, and secures each text that is neither on live nor in a journal. Nothing is changed on the machine. Folders not reached within the limit, files the read did not return and files without text are named in the result.
usage: nice -n 19 python3 -I g1-m03-since-list.py <table of g1-m03-from-store.py> <result.json> <limit minutes> <folder or file>..."""
import base64,glob,hashlib,importlib.util,json,os,subprocess,sys,time

here=os.path.dirname(os.path.abspath(__file__))+"/";spec=importlib.util.spec_from_file_location("m",here+"mesh_read.py");mesh=importlib.util.module_from_spec(spec);spec.loader.exec_module(mesh)
live=here.split(".🧬semio/")[0];held=os.path.expanduser("~/.local/share/semio/own-texts-secured/g1-m03/");table,result,limit,*tops=sys.argv[1:];since=time.mktime(time.strptime("2026.31.12 14:00","%Y.%d.%m %H:%M"))*1000
rows=[line.rstrip("\n").split("\t") for line in open(table,encoding="utf8")];found={row[0]:None for row in rows if row[3]=="fetch from the machine"}
todo=[top for top in tops if os.path.isdir(live+top)];found.update({top:None for top in tops if not os.path.isdir(live+top)});start=time.time();seen=files=0;failed=[]
while todo and time.time()-start<60*float(limit):
    part,todo=todo[:40],todo[40:]
    try:
        answer=subprocess.run([mesh.REPO,"fleet","mesh","call","g1-m03","listing","--json","--language=en","--input="+json.dumps({"dirs":part},ensure_ascii=False)],capture_output=True,text=True,timeout=180).stdout
        reply=json.loads(answer[answer.index("{"):])["result"]
    except Exception:
        failed+=part;continue
    todo+=reply.get("rest") or []
    for row in reply["rows"]:
        seen+=1
        for name,kind,size,written in row.get("entries") or []:
            path=row["dir"]+"/"+name
            if kind=="d":
                if name not in ("target","node_modules",".cache","🗑️generated"):todo.append(path)
            elif kind=="f":
                files+=1
                if written>=since:found[path]={"bytes":size,"writtenMs":written}
    if seen%400<40:print(time.strftime("%T"),"folders",seen,"queued",len(todo),"files",files,"written since 14:00",len(found),flush=True)
print(time.strftime("%T"),"walk ends: folders",seen,"not reached",len(todo),"failed",len(failed),"files",files,"candidates",len(found),flush=True)
paths=list(found);got={};unread=[]
for at in range(0,len(paths),20):
    part=paths[at:at+20];answer=mesh.read("g1-m03",part,120,20)
    if answer is None:
        for path in part:
            one=mesh.call("g1-m03",[path],120)
            if path in one:got[path]=one[path]
            else:unread.append(path)
    else:got.update(answer)
names=set()
wanted={row.get("sha256") for row in got.values()}
for segment in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    with open(segment,encoding="utf8",errors="replace") as lines:
        for line in lines:
            at=line.find('"sha256":"')
            if at>=0 and line[at+10:at+74] in wanted:names.add(line[at+10:at+74])
out=[];
for path,row in got.items():
    sha=row.get("sha256")
    try:
        with open(live+path,"rb") as handle:now=hashlib.sha256(handle.read()).hexdigest()
    except OSError:now=None
    if sha is None:state="not on the machine or not readable"
    elif sha==now:state="on live"
    elif sha in names:state="in a journal"
    else:
        data=base64.b64decode(row["base64"]) if row.get("base64") is not None else None
        if data is None and os.path.isfile("/Users/Shared/semio-store/v1/blobs/"+sha[:2]+"/"+sha):data=open("/Users/Shared/semio-store/v1/blobs/"+sha[:2]+"/"+sha,"rb").read()
        if data is None or hashlib.sha256(data).hexdigest()!=sha:state="unsent, text NOT secured (too large or not returned)"
        else:
            if not os.path.isfile(held+sha):open(held+sha,"wb").write(data)
            known=open(held+sha+".path",encoding="utf8").read().split("\n") if os.path.isfile(held+sha+".path") else []
            open(held+sha+".path","w",encoding="utf8").write("\n".join(dict.fromkeys([*[k for k in known if k],path])));state="secured"
    out.append({"path":path,"sha256":sha,"bytes":(found.get(path) or {}).get("bytes"),"state":state})
json.dump({"folders":seen,"files":files,"notReached":todo,"failedListings":failed,"unread":unread,"rows":out},open(result,"w",encoding="utf8"),ensure_ascii=False,indent=0)
counts={}
for row in out:counts[row["state"]]=counts.get(row["state"],0)+1
print(time.strftime("%T"),"read",len(got),"unread",len(unread),counts)

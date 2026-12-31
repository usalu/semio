"""📒️ Who sent which version of the files whose path contains one of the words, by the journals, newest last; "live" marks the text that is there now. Reads only. Usage, from the checkout root: python3 -I who-sent.py <hours back> <word…>"""
import glob,hashlib,json,os,sys,time
H,W=float(sys.argv[1]),sys.argv[2:];now=time.time();rows=[];cur={}
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if now-os.path.getmtime(f)>H*3600:continue
    for l in open(f,encoding="utf8",errors="replace"):
        if any(w in l for w in W):
            try:r=json.loads(l)
            except ValueError:continue
            t=int(r["hlc"].split("-")[0])/1000
            if now-t<H*3600 and any(w in r["path"] for w in W):rows.append((t,f.split("/")[-3],r["operation"],r["path"],r.get("sha256") or "",(r.get("set") or {}).get("size")))
for t,o,op,p,s,n in sorted(rows):
    if p not in cur:cur[p]=hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else ""
    print(time.strftime("%d %H:%M:%S",time.localtime(t)),o,op,s[:8],"set of",n,"live" if s and s==cur[p] else "",p[-100:])

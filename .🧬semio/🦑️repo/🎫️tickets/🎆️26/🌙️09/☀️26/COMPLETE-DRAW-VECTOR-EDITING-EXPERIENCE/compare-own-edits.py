"""🪞️ Before every cut: compares the files we edited on this Mac (own-edits.txt) by content with the replicas of two other origins and names what is missing here.
Files that differ only because ours is newer are not reported (a peer may not have our edit yet); nothing under 🖍️draw is compared. It reads, never writes.
Run in the repository root: python3 <ticket>/compare-own-edits.py [origin ...] (default g1-m20 g1-m07). Exit 0 = no origin is newer or holds a name we lack."""
import base64,json,os,re,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__)); env={**os.environ,"SEMIO_LANGUAGE":"en"}
paths=[l for l in open(os.path.join(T,"own-edits.txt"),encoding="utf-8").read().splitlines() if l and not l.startswith("#") and "/🖍️draw/" not in l]
names=re.compile(r'(?:\b(?:fn|struct|enum|trait|type|const|static|mod|function|class|interface)\s+|\buse\s[^;]*?::)(\w+)|^\s*"([^"]+)"\s*[:,]|^\s{2,}(\w+),\s*$',re.M)
def words(text): return {next(g for g in m if g) for m in names.findall(text)}
bad=0
for origin in sys.argv[1:] or ["g1-m20","g1-m07"]:
    rows={}
    for i in range(0,len(paths),8):
        out=subprocess.run(["repo","fleet","mesh","call",origin,"read","--input="+json.dumps({"paths":paths[i:i+8]},ensure_ascii=False)],capture_output=True,text=True,env=env).stdout
        try: rows.update({r["path"]:r for r in json.loads(out)["result"]["rows"]})
        except Exception: print(origin,"unreachable or refused:",out[:160].replace("\n"," ")); bad+=1; break
    for path in paths:
        row=rows.get(path)
        if not row or "base64" not in row: continue
        theirs=base64.b64decode(row["base64"]).decode("utf-8","replace")
        ours=open(path,encoding="utf-8").read() if os.path.exists(path) else ""
        if ours==theirs: continue
        missing=sorted(words(theirs)-words(ours)); newer="theirs newer" if not ours or row.get("mtimeMs",0)/1000>os.path.getmtime(path) else "ours newer"
        if newer=="ours newer" and not missing: continue
        print(origin,"DIFF",newer,"missing here:" if missing else "no name missing",",".join(missing[:8]),path)
        bad+=bool(missing) or newer=="theirs newer"
    print(origin,"compared",len(rows),"of",len(paths))
sys.exit(1 if bad else 0)

"""⌛️ Which files wait on a machine that may send? Refreshes its copy (known folders of the last days), then names every text of the last <days> that no journal has for that path: NEW (no machine ever sent the path) and EDIT. New files that are whole over live become `<m>-code-<n>-stage` (code-stages.py: its own checks) after a look at the other machines through once.py; ticket files and the rest are listed for a stage to the main session. Reads the machine only.
Usage: python3 -I waiting-files.py <m18> [minutes back=1440] [--stages] [--no-copy]"""
import collections,glob,json,os,re,sqlite3,subprocess,sys,time,zlib
os.environ.update(GIT_CONFIG_COUNT="1",GIT_CONFIG_KEY_0="core.fsmonitor",GIT_CONFIG_VALUE_0="false")
C=os.path.dirname(os.path.abspath(__file__));m=sys.argv[1];A=[a for a in sys.argv[2:] if not a.startswith("--")];back=float(A[0]) if A else 1440;L=os.path.expanduser("~/.local/share/semio/");R="/Users/ueli/Documents/semio/";S="/Users/Shared/semio-store/v1/origins/"
if "--no-copy" not in sys.argv:
    r=subprocess.run([sys.executable,"-B","-I",C+"/slow-copy.py",m,str(back),"4"],capture_output=True,text=True);end=r.stdout.strip().split("\n")[-1];print(end)
    if r.returncode or " END " not in end:print("COPY FAILED, no statement about",m,"|",r.stderr.strip()[-300:]);raise SystemExit(3)
d=sqlite3.connect("file:"+L+m+"-unsent.sqlite?mode=ro",uri=True,timeout=60);X={p:(s,t,b) for p,s,t,b in d.execute("select path,sha256,mtime_ms,bytes from files where mtime_ms>?",((time.time()-back*60)*1000,)) if "⚡️cache" not in p};seen=collections.defaultdict(set)
for f in glob.glob(S+"*/segments/*.jsonl"):
    if "/._" in f:continue
    for l in open(f,encoding="utf8",errors="replace"):
        i=l.find('"path":"');p=l[i+8:l.find('"',i+8)]
        if p in X:
            j=l.find('"sha256":"');seen[p].add(l[j+10:j+74] if j>=0 else "delete")
new={p:v for p,v in X.items() if not seen[p] and not os.path.lexists(R+p)};edit={p:v for p,v in X.items() if seen[p] and v[0] not in seen[p]};K=lambda D:collections.Counter("ticket" if "🎫️tickets/" in p else "tool" if "🦑️repo/🔨️modules/" in p or "/🏃️process/" in p else "manifest" if re.search(r"(Cargo\.toml|\.lock|package\.json|project\.json)$",p) else "code or data" for p in D)
print(time.strftime("%T"),m,"texts looked at",len(X),"| waiting NEW",len(new),dict(K(new)),"| waiting EDIT",len(edit),dict(K(edit)));old=[time.strftime("%d %H:%M",time.localtime(v[1]/1000)) for v in list(new.values())+list(edit.values())];print("   written",min(old) if old else "-","to",max(old) if old else "-")
for p,v in sorted(edit.items(),key=lambda x:x[1][1])[:8]:print("   edit",time.strftime("%d %H:%M",time.localtime(v[1]/1000)),p[-100:])
json.dump({"at":time.time(),"new":list(new),"edit":list(edit)},open(L+m+"-waiting.json","w"),ensure_ascii=False)
if "--stages" in sys.argv:
    text=lambda s:zlib.decompress(d.execute("select z from texts where sha256=?",(s,)).fetchone()[0]);young=(time.time()-180)*1000;Y={p:text(v[0]) for p,v in new.items() if "🎫️tickets/" not in p and v[1]<young};ns={};exec(open(L+"code-stages.py").read(),ns);out,no=ns["code_stages"](m,Y,f"New files waiting on g1-{m}") if Y else ([],{});print("   STAGES",out,"| left out",collections.Counter(w[:30] for w in no.values()))

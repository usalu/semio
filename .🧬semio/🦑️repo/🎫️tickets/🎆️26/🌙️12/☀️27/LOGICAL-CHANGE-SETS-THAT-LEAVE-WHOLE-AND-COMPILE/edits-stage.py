"""✍️ From <m>-edits.json (waiting-edits.py): the edits that stand exactly on live, still unsent by every journal, as <m>-edits-<n>-tickets/-code/-tool stages for the main session. Checks live = base once more and that no journal got the text meanwhile. Usage: python3 -I edits-stage.py <m15>"""
import glob,hashlib,json,os,re,sqlite3,sys,zlib
os.environ.update(GIT_CONFIG_COUNT="1",GIT_CONFIG_KEY_0="core.fsmonitor",GIT_CONFIG_VALUE_0="false")
m=sys.argv[1];L=os.path.expanduser("~/.local/share/semio/");R="/Users/ueli/Documents/semio/";E=[e for e in json.load(open(L+m+"-edits.json")) if e["kind"]=="over live"];d=sqlite3.connect("file:"+L+m+"-unsent.sqlite?mode=ro",uri=True,timeout=60);left={e["sha"]:e for e in E};last={}
for f in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    if "/._" in f:continue
    for l in open(f,encoding="utf8",errors="replace"):
        i=l.find('"path":"');p=l[i+8:l.find('"',i+8)]
        if any(p==e["path"] for e in E):
            j=l.find('"sha256":"');h=l[l.find('"hlc":"')+7:][:20];last[p]=max(last.get(p,("","")),(h,l[j+10:j+74] if j>=0 else ""))
G={}
for e in E:
    p=e["path"];live=hashlib.sha256(open(R+p,"rb").read()).hexdigest() if os.path.isfile(R+p) else None
    if live==e["sha"] or last.get(p,("",""))[1]==e["sha"]:print("sent by itself meanwhile",p[-70:]);continue
    if last.get(p,("",""))[1]!=live:print("live moves, left out",p[-70:]);continue
    G.setdefault("tickets" if "🎫️tickets/" in p else "tool" if "🦑️repo/" in p else "code",[]).append((p,e["sha"],live))
for k,F in G.items():
    n=max([int(x) for x in re.findall(rf"{m}-edits-(\d+)-{k}-stage"," ".join(os.listdir(L)))] or [0])+1;D=f"{L}{m}-edits-{n}-{k}-stage/"
    for p,s,_ in F:q=D+"tree/"+p;os.makedirs(os.path.dirname(q),exist_ok=True);open(q,"wb").write(zlib.decompress(d.execute("select z from texts where sha256=?",(s,)).fetchone()[0]))
    json.dump({"version":1,"id":f"{m}-edits-{n}-{k}","lane":"agent","title":f"Edits waiting on g1-{m} that stand exactly on live","after":[],"bases":{p:b for p,_,b in F},"deletes":[]},open(D+"stage.json","w"),ensure_ascii=False,indent=1);print(os.path.basename(D[:-1]),len(F))

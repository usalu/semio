"""🧮️ As m08-would-replace.py, for any machine whose waiting texts lie in <m>-unsent.sqlite: what would go out over live if it sent them now. Per file: its saved text, live's text now, who wrote live's version last and when; groups by "live is newer than the waiting text". Copies every live text that the store lacks into <m>-way-back-texts/, so that m08-repair.py --origin=g1-<m> --saved=<m>-would-replace.json --side=<m>-way-back-texts/ can put it back. Names files that the machine wrote since the copy only as far as its full listing knows them. Never asks the machine.
Usage: python3 -I would-replace.py <m06>"""
import collections,glob,hashlib,json,os,shutil,sqlite3,sys,time
m=sys.argv[1];L=os.path.expanduser("~/.local/share/semio/");R="/Users/ueli/Documents/semio/";B="/Users/Shared/semio-store/v1/blobs/";side=L+m+"-way-back-texts/";os.makedirs(side,exist_ok=True);sha=lambda f:hashlib.sha256(open(f,"rb").read()).hexdigest() if os.path.isfile(f) else None
T={p:(s,b,t) for p,s,b,t in sqlite3.connect(f"file:{L}{m}-unsent.sqlite?mode=ro",uri=True).execute("select path,sha256,bytes,mtime_ms from files")};last={p:(h,s,o) for p,h,s,o in sqlite3.connect(f"file:{L}last-events.sqlite?mode=ro",uri=True).execute("select path,hlc,sha,op from last") if p in T}
rows=[];n=collections.Counter();by=collections.Counter()
for p,(s,b,t) in sorted(T.items()):
    now=sha(R+p);e=last.get(p)
    if now==s:n["live has this text by now"]+=1;continue
    if now is None:n["not on live: "+("deleted there" if e and e[2]=="delete" else "new")]+=1;continue
    who=e[0].split("-",2)[2] if e else "hub";when=int(e[0][:13]) if e else 0;newer=when>t;n["live is NEWER" if newer else "the waiting text is newer"]+=1
    if newer:by[who]+=1
    if not os.path.isfile(f"{B}{now[:2]}/{now}") and not os.path.isfile(side+now):shutil.copyfile(R+p,side+now);n["live texts copied aside"]+=1
    rows.append({"path":p,m:s,"m08":s,"live":now,"mtimeMs":t,"liveBy":who,"liveMs":when,"newer":newer})
json.dump({"at":time.time(),"rows":rows},open(L+m+"-would-replace.json","w"),ensure_ascii=False);print(m,len(T),dict(n));print("newer live texts by",by.most_common(8))
F=json.load(open(L+m+"-full.json"));cut=max(t for _,_,t in T.values());new=[p for p,(z,w) in F["files"].items() if w>cut and p not in T and "🎫️tickets" not in p];print("newest text in the copy",time.strftime("%d %b %H:%M",time.localtime(cut/1000)),"| listing",("whole" if F["done"] else f"still {len(F['todo'])} folders to go"),"| files written there later:",len(new))

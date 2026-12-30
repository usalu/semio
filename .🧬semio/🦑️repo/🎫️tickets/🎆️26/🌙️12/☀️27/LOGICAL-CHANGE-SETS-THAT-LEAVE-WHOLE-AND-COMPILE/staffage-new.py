"""🧍️ Builds one m03-code-<n>-stage of the NEW staffage files, by the main session's word of 30 December: only new paths, named by a file that is live, own imports complete (live or in the stage), text fresh from m03, nothing that changed there in the last five minutes, no edit, no join. auto-land.py lands it like every code stage. Reads m03 only.
Usage: python3 -I staffage-new.py [--write]"""
import collections,csv,os,re,sys,time
C=os.path.dirname(os.path.abspath(__file__));L=os.path.expanduser("~/.local/share/semio/");R="/Users/ueli/Documents/semio/";F="🎓️teaching/🏛️architecture/🧍️staffage/";ns={};exec(open(L+"mesh_ask.py").read(),ns);ask=ns["ask"];cs={};exec(open(L+"code-stages.py").read(),cs)
import base64,hashlib
dirs={F.rstrip("/")};files={};todo=[F.rstrip("/")]
while todo:
    rows=ask("m03","listing",todo);todo=[]
    rows=rows[0] if isinstance(rows,tuple) else rows
    for r in rows:
        for name,kind,size,when in r.get("entries") or []:
            p=r["dir"]+"/"+name
            if kind=="d" and name not in("node_modules","🗑️generated","📤️dist","dist",".cache"):todo.append(p)
            elif kind=="f":files[p]=(size,when)
new={p for p in files if not os.path.lexists(R+p)};young={p for p in new if files[p][1]>(time.time()-300)*1000};big={p for p in new if files[p][0]>1000000}
want=sorted(new-young-big);rows=ask("m03","read",want) if want else [];rows=rows[0] if isinstance(rows,tuple) else rows;X={}
for r in rows:
    if "base64" in r:
        b=base64.b64decode(r["base64"])
        if hashlib.sha256(b).hexdigest()==r["sha256"] and r["mtimeMs"]<(time.time()-300)*1000:X[r["path"]]=b
for p in list(X):
    if os.path.lexists(R+p):del X[p]
named=set();text=re.compile(r'''["'](\.{1,2}/[^"'\n]+)["']''')
for d,_,fs in os.walk(R+F):
    if "node_modules" in d:continue
    for n in fs:
        if n.endswith((".ts",".tsx",".mjs")):
            q=os.path.relpath(d,R)
            for s in text.findall(open(os.path.join(d,n),encoding="utf8",errors="replace").read()):named.add(os.path.normpath(q+"/"+s))
sets,late=cs["whole"](X,list(X),R);by={p:s for s in sets for p in s};need=set(q for q in X if q in named);take=set();stack=[p for p in need if p in by]
while stack:
    p=stack.pop()
    if p in take:continue
    take.add(p);stack+=[f for q in cs["imports"](p,X[p]) for f in(q,q+".ts",q+".tsx",q+"/index.ts") if f in by]
    stack+=[os.path.normpath(os.path.dirname(p)+"/"+s) for s in text.findall(X[p].decode("utf8","replace")) if os.path.normpath(os.path.dirname(p)+"/"+s) in by]
print(time.strftime("%T"),"on m03",len(files),"| new",len(new),"| changed in the last 5 min",len(young),"| over 1 MB",len(big),"| read",len(X),"| wait for a file nobody has",len(late),"| named by live or needed",len(take));[print("  waits",p[-70:],"for",q[-60:]) for p,q in list(late.items())[:12]];[print("  young",p[-90:]) for p in sorted(young)[:12]];[print("  take",p[-100:]) for p in sorted(take)]
if "--write" in sys.argv and take:
    src=open(L+"code-stages.py").read().replace("os.path.isfile(L+'code-holds.txt')","False");w={};exec(src,w);print(w["code_stages"]("m03",{p:X[p] for p in take},"New staffage files that live names and lacked, fresh from g1-m03"))

"""Keeps versions of the energy sources outside the replicated tree and reports files that turn back to HEAD."""
import os,subprocess,hashlib,json,time,shutil,sys
root=os.getcwd(); base=".cache/energy-goal/versions"; statef=".cache/energy-goal/guard.json"
R="🧰️framework/🛍️products/💻️os/🔨️modules/"
paths=["✏️s/🔌️plugins/🔋️energy",R+"🔌️plugin/🪟️window-kits",R+"🔌️plugin/📜️declaration",R+"📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🧭️open-with",R+"📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧾️transfer-checkin-tutorial"]
def git(*a,i=None): return subprocess.run(["git",*a],capture_output=True,input=i).stdout
head={}
for rec in git("ls-tree","-r","-z","HEAD","--",*paths).split(b"\0"):
    if rec: meta,p=rec.split(b"\t",1); head[p.decode()]=meta.split()[2].decode()
old={}
for rec in git("ls-tree","-r","-z","142d9e7a8589","--",*paths).split(b"\0"):
    if rec: meta,p=rec.split(b"\t",1); old[p.decode()]=meta.split()[2].decode()
state=json.load(open(statef)) if os.path.exists(statef) else {}
new={}; back=[]; gone=[]; saved=0
for q in paths:
    for d,ds,fs in os.walk(q):
        ds[:]=[x for x in ds if x not in("node_modules","target","dist")]
        for f in fs:
            p=os.path.join(d,f)
            try: b=open(p,"rb").read()
            except OSError: continue
            if len(b)>4_000_000: continue
            h=hashlib.sha1(b"blob %d\0"%len(b)+b).hexdigest(); new[p]=h
            if head.get(p)!=h:
                o=os.path.join(base,h[:2],h)
                if not os.path.exists(o): os.makedirs(os.path.dirname(o),exist_ok=True); open(o,"wb").write(b); saved+=1
            elif p in state and state[p]!=h: back.append((p,state[p]))
low={p.lower() for p in new}; here=set(new.values()); gone=[p for p in state if p not in new and head.get(p)!=state[p] and p.lower() not in low and state[p] not in here]
json.dump(new,open(statef,"w"),ensure_ascii=False)
with open(".cache/energy-goal/history.jsonl","a") as f:
    for p,h in new.items():
        if state.get(p)!=h: f.write(json.dumps({"t":int(time.time()),"p":p,"h":h},ensure_ascii=False)+"\n")
if "-v" in sys.argv: print("files",len(new),"changed against HEAD",sum(head.get(p)!=h for p,h in new.items()),"saved",saved)
if len(back)+len(gone): print("GUARD: back to HEAD %d, removed %d: "%(len(back),len(gone))+"; ".join([p[-90:]+" was "+h[:10] for p,h in back[:6]]+[p[-90:] for p in gone[:6]]))

cf='.cache/f/conflicts/events.jsonl'; mark='.cache/energy-goal/conflicts.mark'; last=int(open(mark).read()) if os.path.exists(mark) else int(time.time()*1000)-60000; seen={}
for l in open(cf,errors='replace'):
    try: r=json.loads(l)
    except ValueError: continue
    if r['atMs']>last-180000:
        last2=r['atMs']; seen['_']=max(seen.get('_',0),last2)
        if any(r['path'].startswith(q) for q in paths) and os.path.exists(r['path']) and hashlib.sha256(open(r['path'],'rb').read()).hexdigest()==r['sha256']: seen[r['path']]=r['hlc'][21:]
open(mark,'w').write(str(max(last,seen.pop('_',0))))
import glob
def blob(b): return hashlib.sha1(b"blob %d\0"%len(b)+b).hexdigest()
known={}
for l in open('.cache/energy-goal/history.jsonl'):
    r=json.loads(l); known.setdefault(r['p'],set()).add(r['h'])
restored=[]
for p in [p for p in seen if p.startswith("✏️s/🔌️plugins/🔋️energy")]:
    try: live=open(p,'rb').read()
    except OSError: continue
    h=blob(live); c=[]
    for f in glob.glob('.cache/f/lost/*/.lost.json'):
        d=json.load(open(f))
        if d['path']==p: c.append((os.stat(f).st_ctime,os.path.join(os.path.dirname(f),d['name'])))
    if not c: continue
    when,src=max(c); ours=open(src,'rb').read()
    if time.time()-when<900 and blob(ours)!=h and blob(ours)!=old.get(p) and (h==old.get(p) or h in known.get(p,set())-{blob(ours)}):
        open(p,'wb').write(ours); restored.append(p); seen.pop(p)
if restored: print('GUARD: restored %d after a stale version from another machine: '%len(restored)+'; '.join(x[-90:] for x in restored[:6]))
rf='.cache/energy-goal/reported.json'; rep=json.load(open(rf)) if os.path.exists(rf) else {}
seen={p:o for p,o in seen.items() if time.time()-rep.get(p,0)>1800}; rep.update({p:time.time() for p in seen}); json.dump(rep,open(rf,'w'),ensure_ascii=False)
if seen: print('GUARD: replaced by another machine %d: '%len(seen)+'; '.join(o+' '+p[-90:] for p,o in list(seen.items())[:6]))

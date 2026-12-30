"""For each put without a base over another machine's text (7 days): is the replaced text the nearest earlier version?"""
import glob,json,time,collections,os,re,multiprocessing as mp,sys
S="/Users/Shared/semio-store/v1/";now=time.time();T0=str(int((now-7*86400)*1000))
def read(f):
  R=[]
  for l in open(f,encoding="utf8",errors="replace"):
    try:e=json.loads(l)
    except ValueError:continue
    p=e.get("path","")
    if p and e.get("hlc") and not p.startswith((".git/",".cache/")):R.append((p,e["hlc"],f.split("/")[-3],e.get("operation")=="put" and e.get("sha256") or "",e.get("base") or ""))
  return R
def words(s):
  try:d=open(f"{S}blobs/{s[:2]}/{s}","rb").read()
  except OSError:return None
  if len(d)>400000 or b"\0" in d:return None
  return collections.Counter(re.findall(r"\w+|[^\w\s]",d.decode("utf8","replace")))
def raw(s):
  try:d=open(f"{S}blobs/{s[:2]}/{s}","rb").read()
  except OSError:return None
  return None if len(d)>400000 or b"\0" in d else d.decode("utf8","replace")
def ids(t):return set(re.findall(r"[A-Za-z_][A-Za-z0-9_]{3,}",t))
def near(j):
  p,h,o,s,head,old=j;t=raw(s);H=raw(head);q={"path":p,"machine":o,"hlc":h,"sha":s,"head":head}
  if t is None or H is None:return {**q,"class":"no text"}
  W=lambda x:collections.Counter(re.findall(r"\w+|[^\w\s]",x));w=W(t);sim=lambda a:2*sum((a&w).values())/max(1,sum(a.values())+sum(w.values()))
  sh=sim(W(H));best=0;bv="";prev=None
  for v in old:
    x=raw(v)
    if x is None:continue
    prev=v if v==old[-1] else prev
    k=sim(W(x))
    if k>best:best,bv=k,v
  L=collections.Counter(l.strip() for l in H.split("\n") if l.strip());N=collections.Counter(l.strip() for l in t.split("\n") if l.strip());miss=sum((L-N).values())
  gone=ids(H)-ids(t);base=raw(old[-1]) if old else None
  added=ids(H)-ids(base) if base is not None else None
  return {**q,"class":"only" if not old else "head" if sh>=best else "older","head_sim":sh,"best":best,"near":bv,"lines":sum(L.values()),"missing":miss,"ids":len(ids(H)),"gone":len(gone),"added":None if added is None else len(added),"added_gone":None if added is None else len(added&gone),"age":None}
if __name__=="__main__":
  P=collections.defaultdict(list)
  with mp.Pool(3) as pool:
    for R in pool.imap_unordered(read,glob.glob(S+"origins/*/segments/*.jsonl")):
      for r in R:P[r[0]].append(r[1:])
    J=[]
    for p,v in P.items():
      v.sort();head=None;seen=[]
      for h,o,s,b in v:
        if h>=T0 and s and not b and head and head[1] and head[1]!=s and head[0]!=o:J.append((p,h,o,s,head[1],[x for x in dict.fromkeys(seen) if x not in(s,head[1])][-25:]))
        if head is None or s!=head[1]:head=(o,s)
        if s:seen.append(s)
    R=pool.map(near,J,4)
  open("/private/tmp/claude-501/s/674122053150/scratchpad/near2.json","w").write(json.dumps(R,ensure_ascii=False));print(len(R))

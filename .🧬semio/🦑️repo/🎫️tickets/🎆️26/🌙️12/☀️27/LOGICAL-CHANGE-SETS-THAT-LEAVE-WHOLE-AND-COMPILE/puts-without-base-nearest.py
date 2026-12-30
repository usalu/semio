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
def near(j):
  p,h,o,s,head,old=j;t=words(s);H=words(head)
  if t is None or H is None:return (p,o,"no text",0,0)
  sim=lambda a:2*sum((a&t).values())/max(1,sum(a.values())+sum(t.values()))
  sh=sim(H);best=(0,"")
  for v in old:
    w=words(v)
    if w is not None:best=max(best,(sim(w),v))
  k="only version" if not old else "head nearest" if sh>=best[0] else "older nearest"
  return (p,o,k,sh,best[0])
if __name__=="__main__":
  P=collections.defaultdict(list)
  with mp.Pool(4) as pool:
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
  C=collections.Counter(r[2] for r in R);print(len(R),dict(C))
  for k in C:
    q=[r[3] for r in R if r[2]==k];print(k,"similarity to replaced: >=.95",sum(x>=.95 for x in q),".8-.95",sum(.8<=x<.95 for x in q),".5-.8",sum(.5<=x<.8 for x in q),"<.5",sum(x<.5 for x in q))
  back=[r for r in R if r[2]=="older nearest" and r[4]>.999];print("older text word for word again:",len(back))
  json.dump(R,open(sys.path[0]+"/nearest.json" if sys.path[0] else "/private/tmp/claude-501/s/674122053150/scratchpad/nearest.json","w"),ensure_ascii=False) if 0 else open("/private/tmp/claude-501/s/674122053150/scratchpad/nearest.json","w").write(json.dumps(R,ensure_ascii=False))

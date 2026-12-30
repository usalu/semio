"""Counts puts without a base over an existing file, per machine, last 7 days."""
import glob,json,time,collections,multiprocessing as mp
now=time.time();T0=str(int((now-7*86400)*1000))
def read(f):
  o=f.split("/")[-3];R=[]
  for l in open(f,encoding="utf8",errors="replace"):
    try:e=json.loads(l)
    except ValueError:continue
    p=e.get("path","")
    if not p or not e.get("hlc") or p.startswith((".git/",".cache/")):continue
    R.append((p,e["hlc"],o,e.get("operation")=="put" and e.get("sha256") or "",e.get("base") or ""))
  return R
if __name__=="__main__":
  P=collections.defaultdict(list)
  with mp.Pool(4) as pool:
    for R in pool.imap_unordered(read,glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl")):
      for p,h,o,s,b in R:P[p].append((h,o,s,b))
  C=collections.Counter();M=collections.defaultdict(collections.Counter);D=collections.Counter();G=collections.Counter();X=collections.Counter();K=collections.Counter();V={};first=min(e[0] for v in P.values() for e in v);F=collections.defaultdict(set)
  for p,v in P.items():
    v.sort();head=None
    for h,o,s,b in v:
      if h>=T0 and s:
        C["puts"]+=1
        if not b:
          C["no base"]+=1
          if head is None:k="new path"
          elif head[1]=="":k="over a deletion"
          elif head[1]==s:k="same text"
          elif head[0]==o:k="over own newer/older"
          else:k="OVER ANOTHER MACHINE'S TEXT"
          C[k]+=1;M[o][k]+=1
          if k.startswith("OVER"):
            g=(int(h[:13])-int(head[2][:13]))/1000;G["<60 s" if g<60 else "<1 h" if g<3600 else "<24 h" if g<86400 else ">=24 h"]+=1;X[p.split("/")[0]+("/tickets" if "tickets" in p else "")+(" lock" if p.endswith("Cargo.lock") else "")]+=1;K[(p,s)]+=1;V[p]=(h,s)
          if k.startswith("OVER"):D[time.strftime("%m-%d",time.localtime(int(h[:13])/1000))]+=1;F["paths"].add(p)
        elif head and head[1] and head[1]!=b and head[1]!=s:C["with a base that is not the head"]+=1
      if head is None or s!=head[1]:head=(o,s,h)
  print("journals reach back to",time.strftime("%m-%d %H:%M",time.localtime(int(first[:13])/1000)));print(dict(C));print("paths",len(F["paths"]),"per day",sorted(D.items()))
  print("age of the replaced text",dict(G));print("where",X.most_common(12))
  st=sum(1 for p,(h,s) in V.items() if sorted(P[p])[-1][2]==s);print("paths whose last base-less text is still the newest",st,"of",len(V))
  for o,c in sorted(M.items(),key=lambda x:-x[1]["OVER ANOTHER MACHINE'S TEXT"]):print(o,dict(c))

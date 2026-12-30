"""Rule for a put without a base, by position: aligns lines in order instead of counting them. Rows: near2.json; verdicts: near6.json"""
import json,collections,difflib,sys,multiprocessing as mp,time
S="/Users/Shared/semio-store/v1/blobs/";D="/private/tmp/claude-501/s/674122053150/scratchpad/"
def X(s):return [x.strip() for x in open(f"{S}{s[:2]}/{s}",encoding="utf8",errors="replace").read().split("\n") if x.strip()]
def same(a,b):
  m=set();
  for i,j,n in difflib.SequenceMatcher(None,a,b,autojunk=False).get_matching_blocks():m.update(range(i,i+n))
  return m
def rule(r):
  h,t=X(r["head"]),X(r["sha"]);kept=same(h,t);miss=len(h)-len(kept);r["missing"]=miss;r["lines"]=len(h)
  if not miss:return "take: all lines"
  n=0
  if r["near"]:
    o=X(r["near"]);both=same(h,o);added=set(range(len(h)))-both;gone=set(range(len(o)))-same(o,h);n=len(added)+len(gone);r["edits"]=n
  if not n:
    if r["head_sim"]<.8 and miss>.1*len(h):return "hold: far"
    return "take: only version" if r["gone"]<=.05*max(1,r["ids"]) else "hold: names lost"
  back=len(gone&same(o,t)) if gone else 0;r["has"]=(len(added&kept)+len(gone)-back)/n
  if r["has"]<.85:return "hold: edits missing"
  if r["head_sim"]<.8 and miss>.1*len(h):return "hold: far"
  if r["added"] and r["added"]>=5 and r["added_gone"]>.1*r["added"]:return "hold: names lost"
  return "take: has the edits"
def one(r):r["rule"]=rule(r);return r
if __name__=="__main__":
  R=[r for r in json.load(open(D+"near2.json")) if r["class"]!="no text"];t0=time.time()
  with mp.Pool(3) as p:R=p.map(one,R,4)
  json.dump(R,open(D+"near6.json","w"),ensure_ascii=False);C=collections.Counter(r["rule"] for r in R)
  print(round(time.time()-t0),"s",sorted(C.items()),"take",sum(v for k,v in C.items() if k[0]=="t"),"hold",sum(v for k,v in C.items() if k[0]=="h"))
  O={(r["path"],r["hlc"]):r["rule"] for r in json.load(open(D+"near4.json"))}
  for r in R:
    if "partition-identity" in r["path"] or("flow-grant/🟦️.ts" in r["path"] and r["machine"]=="g1-m21"):print(r["path"][-50:],r["rule"],round(r.get("has",9),2))
  c=[r for r in R if O[(r["path"],r["hlc"])][:4]!=r["rule"][:4]];print("changed",len(c))
  for r in c[:30]:print("  ",O[(r["path"],r["hlc"])],"->",r["rule"],r["machine"],"/".join(r["path"].split("/")[-3:])[-66:],"has",round(r.get("has",9),2),"of",r.get("edits"),"miss",r["missing"],"/",r["lines"])

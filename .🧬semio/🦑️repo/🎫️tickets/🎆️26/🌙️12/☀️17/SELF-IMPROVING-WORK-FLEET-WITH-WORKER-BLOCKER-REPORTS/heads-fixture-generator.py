#!/usr/bin/env python3
"""Authors the shared fixture of the head divergence self-check. Inputs and the expectations of the comparisons, findings and heal verdicts are written by hand below; only the hashed values (buckets, roots, bucket indexes) come from the oracle functions, whose FNV-1a vectors are the published ones. Run once; the output is the checked-in fixture."""
import importlib.util,json,os,sys
HEADS="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🎣️tiers/🪞️heads"
sys.argv=["x"]
src=open(os.path.join(HEADS,"🧪️tests","🐍️.py"),encoding="utf8").read().split("for case in FIXTURE[\"hashes\"]")[0].replace('FIXTURE=json.load(open(os.path.join(HERE,"🧫️fixtures","🔣️.json"),encoding="utf8"))','FIXTURE={}').replace('HERE=os.path.dirname(os.path.abspath(__file__))','HERE=%r'%os.path.join(HEADS,"🧪️tests"))
ns={}
exec(compile(src,"oracle","exec"),ns)
b=ns["bucket_of"];summary=ns["summary"]
def hlc(ms,seq,origin): return "%013d-%06d-%s"%(ms,seq,origin)
T0=1797564000000
def cut(**kw): return {k.replace("_","-"):{"segment":v[0],"bytes":v[1]} for k,v in kw.items()}
BASE=cut(g1_m14=(129,500),g1_server=(1481,900),g1_m01=(70,10))
def rows(*items): return [{"path":p,"hlc":h} for p,h in items]
P="🧰️framework/nx@23.2.0.patch";Q="src/b.ts";R="src/c.ts";S="docs/d.md"
common=[("src/a.ts",hlc(T0+1000,0,"g1-m01")),(Q,hlc(T0+2000,0,"g1-m02")),(R,hlc(T0+3000,0,"g1-m03")),(S,hlc(T0+4000,0,"g1-m04"))]
link1=hlc(T0+274839,0,"g1-m14");link4=hlc(T0+371316,0,"g1-m14");fix=hlc(T0+9999000,0,"g1-server")
def side(origin,cursors,rws): return {"originId":origin,"cursors":cursors,"rows":rws}
ref_rows=rows(*common,(P,link4))
fixture={"version":1}
fixture["hashes"]=[{"text":t,"fnv32":f,"bucket":int(f[-2:],16)} for t,f in [("","811c9dc5"),("a","e40c292c"),("foobar","bf9cf968")]]
fixture["summaries"]=[]
def add_summary(name,limit,rws): fixture["summaries"].append({"name":name,"limit":limit,"rows":rws,"expected":summary(rws,limit)})
add_summary("no rows",4,[])
add_summary("fewer rows than the limit lists all and has no floor",8,rows(*common))
add_summary("more rows than the limit keep the newest and name the floor",3,rows(*common,(P,link4)))
add_summary("equal hlcs sort by path",2,rows(("b",hlc(T0,0,"g1-m01")),("a",hlc(T0,0,"g1-m01")),("c",hlc(T0,0,"g1-m01"))))
add_summary("a path of another script counts in its bucket",4,rows(("src/ü.ts",hlc(T0,1,"g1-m01")),("日本語/ファイル.txt",hlc(T0,2,"g1-m02"))))
add_summary("a path beyond the byte bound is counted but never listed",4,rows(("x/"+"y"*600,hlc(T0,3,"g1-m01")),("short",hlc(T0,4,"g1-m01"))))
fixture["relations"]=[]
def rel(name,l,r,e): fixture["relations"].append({"name":name,"left":l,"right":r,"expected":e})
rel("the same cut",BASE,BASE,"equal")
rel("one origin ahead",cut(g1_m14=(129,501),g1_server=(1481,900),g1_m01=(70,10)),BASE,"ahead")
rel("a later segment is ahead whatever the bytes",cut(g1_m14=(130,0),g1_server=(1481,900),g1_m01=(70,10)),BASE,"ahead")
rel("one origin behind",cut(g1_m14=(129,499),g1_server=(1481,900),g1_m01=(70,10)),BASE,"behind")
rel("ahead in one origin and behind in another",cut(g1_m14=(130,0),g1_server=(1481,899),g1_m01=(70,10)),BASE,"apart")
rel("an origin the other does not know counts from zero",cut(g1_m14=(129,500),g1_server=(1481,900),g1_m01=(70,10),g1_m09=(1,1)),BASE,"ahead")
rel("an origin only the reference knows leaves the worker behind",cut(g1_m14=(129,500)),BASE,"behind")
rel("two empty cuts",{},{},"equal")
fixture["compares"]=[]
def cmp(name,limit,ref,oth,exp): fixture["compares"].append({"name":name,"limit":limit,"reference":ref,"other":oth,"expected":exp})
def row(path,reference,other,bound=None): return {"path":path,"reference":reference,"other":other,"bound":bound}
def comparison(relation,verdict,buckets,paths): return {"relation":relation,"verdict":verdict,"buckets":sorted(buckets),"paths":paths}
refside=side("g1-server",BASE,ref_rows)
cmp("equal cuts and equal heads are the same",8,refside,side("g1-m02",BASE,ref_rows),comparison("equal","same",[],[]))
cmp("a receiver that kept the first link of a chain is named with both hlcs (nx@23.2.0.patch)",8,refside,side("g1-m02",BASE,rows(*common,(P,link1))),comparison("equal","diverged",[b(P)],[row(P,link4,link1)]))
cmp("a path the receiver never applied is named without its head",8,refside,side("g1-m02",BASE,rows(*common)),comparison("equal","diverged",[b(P)],[row(P,link4,None)]))
cmp("a path the receiver still holds and the reference deleted is named",8,refside,side("g1-m02",BASE,rows(*common,(P,link4),("old/gone.ts",link1))),comparison("equal","diverged",[b("old/gone.ts")],[row("old/gone.ts",None,link1)]))
cmp("a full sample bounds the side that does not list the path",2,refside,side("g1-m02",BASE,rows(*common,(P,hlc(T0+500,0,"g1-m14")))),comparison("equal","diverged",[b(P)],[row(P,link4,None,"other")]))
newer=[("n/1.ts",hlc(T0+20000000,0,"g1-m05")),("n/2.ts",hlc(T0+20000100,0,"g1-m05"))]
cmp("a path older than both full samples is located to its bucket only",2,side("g1-server",BASE,rows(*common,(P,link4),*newer)),side("g1-m02",BASE,rows(*common,(P,link1),*newer)),comparison("equal","diverged",[b(P)],[]))
cmp("a head below the floor of the other side that is not newer than the floor is not placed",2,side("g1-server",BASE,rows(*common,(P,link1),*newer)),side("g1-m02",BASE,rows(*common,*newer)),comparison("equal","diverged",[b(P)],[]))
many=[("m/%02d.ts"%i,hlc(T0+30000000+i,0,"g1-m06")) for i in range(10)]
manyold=[(p,hlc(T0+1000+i,0,"g1-m07")) for i,(p,_) in enumerate(many)]
exp=[row(p,h,o) for (p,h),(_,o) in zip(many,manyold)]
cmp("at most the maximum number of paths is named, sorted by path",64,side("g1-server",BASE,rows(*many)),side("g1-m02",BASE,rows(*manyold)),comparison("equal","diverged",[b(p) for p,_ in many],exp[:8]))
ahead=cut(g1_m14=(129,501),g1_server=(1481,900),g1_m01=(70,10))
cmp("a worker that is ahead and holds an older head than the reference is named without buckets",8,refside,side("g1-m02",ahead,rows(*common,(P,link1))),comparison("ahead","diverged",[],[row(P,link4,link1)]))
cmp("a worker that is ahead and holds a newer head is in order",8,refside,side("g1-m02",ahead,rows(*common,(P,fix))),comparison("ahead","same",[],[]))
cmp("a worker that is ahead and lacks a path may have deleted it later",8,refside,side("g1-m02",ahead,rows(*common)),comparison("ahead","same",[],[]))
cmp("a worker that is ahead and does not list a path of a full sample holds an older head",2,refside,side("g1-m02",ahead,rows(*common,(P,link1),*newer)),comparison("ahead","same",[],[]))
cmp("a worker that is behind is not judged",8,refside,side("g1-m02",cut(g1_m14=(129,400),g1_server=(1481,900),g1_m01=(70,10)),rows(*common,(P,link1))),comparison("behind","unsettled",[],[]))
cmp("a worker apart from the reference is not judged",8,refside,side("g1-m02",cut(g1_m14=(130,0),g1_server=(1481,800),g1_m01=(70,10)),rows(*common,(P,link1))),comparison("apart","unsettled",[],[]))
fixture["findings"]=[]
def fnd(name,limit,now,recs,exp): fixture["findings"].append({"name":name,"limit":limit,"nowMs":now,"records":recs,"expected":exp})
def rec(origin,cursors,rws,age=1000): return {"originId":origin,"ageMs":age,"cursors":cursors,"rows":rws}
def found(worker,against,reference,buckets,paths): return {"worker":worker,"against":against,"reference":reference,"verdict":"diverged","buckets":sorted(buckets),"paths":paths}
NOW=T0+30000000
fnd("the authority is the reference: only the diverged worker is named",8,NOW,[rec("g1-server",BASE,ref_rows),rec("g1-m01",BASE,ref_rows),rec("g1-m02",BASE,rows(*common,(P,link1))),rec("g1-m03",cut(g1_m14=(129,400),g1_server=(1481,900),g1_m01=(70,10)),rows(*common,(P,link1)))],[found("g1-m02","authority","g1-server",[b(P)],[row(P,link4,link1)])])
fnd("a record older than the fresh bound is ignored, also the authority",8,NOW,[rec("g1-server",BASE,ref_rows,10**9),rec("g1-m01",BASE,ref_rows),rec("g1-m02",BASE,rows(*common,(P,link1)))],[])
fnd("without an authority record the majority of the equal cut is the reference",8,NOW,[rec("g1-m01",BASE,ref_rows),rec("g1-m02",BASE,ref_rows),rec("g1-m03",BASE,rows(*common,(P,link1)))],[found("g1-m03","majority","g1-m01",[b(P)],[row(P,link4,link1)])])
fnd("a tie has no majority",8,NOW,[rec("g1-m01",BASE,ref_rows),rec("g1-m02",BASE,ref_rows),rec("g1-m03",BASE,rows(*common,(P,link1))),rec("g1-m04",BASE,rows(*common,(P,link1)))],[])
fnd("a worker behind the authority is judged by the majority of its own cut",8,NOW,[rec("g1-server",BASE,ref_rows),rec("g1-m01",cut(g1_m14=(129,400)),rows(*common,(P,link4))),rec("g1-m02",cut(g1_m14=(129,400)),rows(*common,(P,link4))),rec("g1-m03",cut(g1_m14=(129,400)),rows(*common,(P,link1)))],[found("g1-m03","majority","g1-m01",[b(P)],[row(P,link4,link1)])])
fnd("a worker alone at its cut has no one to differ from",8,NOW,[rec("g1-m01",BASE,ref_rows),rec("g1-m02",cut(g1_m14=(129,400)),rows(*common,(P,link1)))],[])
fnd("findings are sorted by worker",8,NOW,[rec("g1-server",BASE,ref_rows),rec("g1-m09",BASE,rows(*common,(P,link1))),rec("g1-m03",BASE,rows(*common))],[found("g1-m03","authority","g1-server",[b(P)],[row(P,link4,None)]),found("g1-m09","authority","g1-server",[b(P)],[row(P,link4,link1)])])
fixture["heals"]=[]
SA="a"*64;SB="b"*64;SC="c"*64
def ok(**kw):
    base={"path":P,"relation":"equal","referenceSha":SB,"otherSha":SA,"file":SB,"older":"ok","attested":"ok","attempts":0,"lastMs":None,"nowMs":T0}
    base.update(kw);return base
def heal(name,exp,**kw): fixture["heals"].append({"name":name,"input":ok(**kw),"expected":exp})
heal("a receiver holding an older link of an attested chain is repaired","republish")
heal("a worker that is ahead is repaired as well","republish",relation="ahead")
heal("the third attempt of the window is still allowed","republish",attempts=2,lastMs=T0-1800000)
heal("a path under .git is never answered","excluded",path=".git/index")
heal("a path of the replica cache is never answered","excluded",path=".cache/f/state.json")
heal("a lock file is never answered","excluded",path="web/bun.lock")
heal("a path that climbs out is never answered","excluded",path="a/../b")
heal("a worker that is behind is not judged","unsettled",relation="behind")
heal("a worker apart from the reference is not judged","unsettled",relation="apart")
heal("a reference head that is no put has nothing to republish","no-head",referenceSha=None)
heal("a worker head the journal does not resolve is left to the operator","unknown",otherSha=None)
heal("equal contents need no repair","same",otherSha=SB)
heal("a coordinator file that moved on is not republished","moved",file=SC)
heal("a coordinator file that is absent is not republished","moved",file=None)
heal("a coordinator file that is no plain file is not republished","moved",file="other")
heal("content that is no older link of the chain is left to the operator","not-older",older="missing")
heal("a final link the publisher did not attest is left to the operator","unattested",attested="missing")
heal("the attempts of the window are used up","exhausted",attempts=3)
heal("a recent attempt cools down","cooling",attempts=1,lastMs=T0-1799999)
json.dump(fixture,open(os.path.join(HEADS,"🧪️tests","🧫️fixtures","🔣️.json"),"w",encoding="utf8"),ensure_ascii=False,indent=1)
print("written")

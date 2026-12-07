import sys,json,hashlib,os
# usage: RS84-inst.py <tag in m/> : install resolved file <tag> (path file lists stage/path/tip/hash) as tree, set base to tip content
tag=sys.argv[1];m="../../🗑️generated/RS84/m/"
S,p,tip,h=open(m+tag+".path",encoding="utf8").read().split("\n")[:4]
c=open(tip+"/"+p,"rb").read();assert hashlib.sha256(c).hexdigest()==h
os.makedirs(S+"/base",exist_ok=True);open(S+"/base/"+h,"wb").write(c)
t=open(m+tag,"rb").read();assert b"<<<<<<< stage" not in t
open(S+"/tree/"+p,"wb").write(t)
d=json.load(open(S+"/stage.json"));d["bases"][p]=h;json.dump(d,open(S+"/stage.json","w"),ensure_ascii=False,indent=1);print("installed",tag)

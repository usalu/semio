import json,os,shutil,sys
src,out=sys.argv[1],sys.argv[2];pre=sys.argv[3:]
shutil.rmtree(out,ignore_errors=True);os.makedirs(out+"/tree");os.makedirs(out+"/base")
j=json.load(open(src+"/stage.json"));n=0;bases={}
for r,_,fs in os.walk(src+"/tree"):
    for f in fs:
        s=os.path.join(r,f);p=os.path.relpath(s,src+"/tree")
        if any(p.startswith(x) for x in pre):
            t=os.path.join(out,"tree",p);os.makedirs(os.path.dirname(t),exist_ok=True);shutil.copy(s,t);n+=1
            b=j["bases"].get(p);bases[p]=b
            if b and os.path.exists(f"{src}/base/{b}"):shutil.copy(f"{src}/base/{b}",f"{out}/base/{b}")
json.dump({"version":1,"id":"RS79S","lane":"RS79","title":"RS79 subset","bases":bases,"deletes":[]},open(out+"/stage.json","w"),ensure_ascii=False,indent=1)
print(n)

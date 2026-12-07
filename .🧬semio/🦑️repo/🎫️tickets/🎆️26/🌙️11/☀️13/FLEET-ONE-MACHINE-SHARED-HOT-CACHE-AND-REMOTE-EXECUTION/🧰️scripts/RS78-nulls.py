import json,os,sys
sid=sys.argv[1];d=json.load(open(sid+"/stage.json"));t=sid+"/tree";n=0;R="/Users/ueli/Documents/semio/"
for r,_,f in os.walk(t):
    for x in f:
        p=os.path.relpath(os.path.join(r,x),t)
        if p not in d["bases"]:
            assert not os.path.exists(R+p),p
            d["bases"][p]=None;n+=1
json.dump(d,open(sid+"/stage.json","w"),ensure_ascii=False,indent=1);print(sid,"explicit null bases added:",n)

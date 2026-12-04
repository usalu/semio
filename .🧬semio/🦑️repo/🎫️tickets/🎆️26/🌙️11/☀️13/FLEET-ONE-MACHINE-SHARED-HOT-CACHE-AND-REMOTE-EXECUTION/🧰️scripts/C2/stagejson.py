import hashlib,json,os
S="/Users/ueli/semio-wave-sp/1203/C2/stage"
L="/Users/ueli/Documents/semio"
bases={}
for d,_,fs in os.walk(S+"/tree"):
    for f in fs:
        rel=os.path.relpath(os.path.join(d,f),S+"/tree")
        live=os.path.join(L,rel)
        if os.path.exists(live):
            bases[rel]=hashlib.sha256(open(live,"rb").read()).hexdigest()
deletes=["🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🏷️retention/🧪️sharing/🟦️.ts"]
for x in deletes:
    bases[x]=hashlib.sha256(open(os.path.join(L,x),"rb").read()).hexdigest()
j=json.load(open(S+"/stage.json"))
j["id"]="stage-C2-cache-governor-and-packed-sidecars"
j["lane"]="C2"
j["title"]="Cache server: the memory governor never collects synchronously and backs off when a collection gains nothing; sidecars are held as packed words over shared pools instead of parsed objects"
j["bases"]=dict(sorted(bases.items()))
j["deletes"]=deletes
j["after"]=[]
json.dump(j,open(S+"/stage.json","w"),ensure_ascii=False,indent=1)
print(len(bases))

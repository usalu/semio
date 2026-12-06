import hashlib,json,sys

def main():
    shape=json.loads(sys.argv[2])
    observations=[{"kind":"file","path":"/w/🧰️framework/🛍️products/📦️owner-%d/🔨️modules/📋️file-%d.ts"%(index%shape["owners"],index),"fact":{"version":1,"size":index*7%9973,"digest":hashlib.sha256(str(index).encode()).hexdigest()}} for index in range(shape["observations"])]
    owners=[{"suffix":"owner-%d\0[[],[]]"%index,"facts":{"closure":index,"imports":["a%d"%value for value in range(shape["facts"])]},"rows":[(index*shape["stride"]+step*13)%shape["observations"] for step in range(shape["rows"])]} for index in range(shape["owners"])]
    memo={"version":2,"format":"a"*64,"scope":"s"*64,"admission":{"owners":["o"],"files":["o/📋️project.json"],"targets":{},"inputs":{},"catalogProviders":[]},"observations":observations,"owners":owners}
    open(sys.argv[1],"w",encoding="utf8").write(json.dumps(memo,ensure_ascii=False,separators=(",",":")))
    print(json.dumps({"observations":len(observations),"owners":len(owners),"rows":sum(len(owner["rows"]) for owner in owners),"bytes":len(json.dumps(memo,ensure_ascii=False,separators=(",",":")).encode("utf8"))}))

main()

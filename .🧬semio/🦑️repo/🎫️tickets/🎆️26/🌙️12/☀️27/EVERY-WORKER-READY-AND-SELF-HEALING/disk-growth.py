"""📈️ Compares the disk counts of one machine over several status answers: folders, categories and images that changed by more than 0.2 GiB. Usage: python3 disk-growth.py <file>..."""
import json,sys,os,time
G=2**30; D=os.path.join(os.path.dirname(os.path.abspath(__file__)),"🗑️generated","w"); S=[json.loads(open(f"{D}/{f}").read())["result"] for f in sys.argv[1:]]
at=lambda ms:time.strftime("%H:%M:%S",time.localtime(ms/1000))
print([(at(s["wallMs"]),"free",round(s["diskFreeBytes"]/G,2),"census",at(s["disk"]["census"]["startedMs"]),at(s["disk"]["census"]["updatedMs"]),"siblings",round(s["disk"]["census"]["volume"]["siblingBytes"]/G,2),"data",round(s["disk"]["census"]["volume"]["dataBytes"]/G,2)) for s in S])
def table(name,get):
    maps=[{k:(b or 0) for k,b in get(s)} for s in S]
    for k in sorted(set().union(*maps)):
        v=[m.get(k,0) for m in maps]
        if max(v)-min(v)>0.2*G: print(name,k[:110],[round(x/G,2) for x in v])
table("folder",lambda s:[(r["path"],r["bytes"]) for r in s["disk"]["census"]["rows"]]); table("category",lambda s:[(c["name"],c["bytes"]) for c in s["disk"]["categories"]]); table("image",lambda s:[(i["path"],i["bytes"]) for i in s["disk"]["census"]["images"]])

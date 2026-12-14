import time,sys
td=open("/tmp/td.txt").read().strip()
G=f"/Users/ueli/Documents/semio/{td}/🗑️generated/sonnet-model-catalog"
end=time.time()+float(sys.argv[1])
def rd(n):
    try: return open(G+"/"+n).read()
    except: return ""
while time.time()<end and "assimp child" not in rd("fbx-mem.out") and "ended" not in rd("fbx-mem.out"): time.sleep(3)
print("\n".join(l[:300] for l in rd("fbx-mem.out").splitlines() if l.startswith("[fbx]")))
print(rd("guard3.out")[-200:])

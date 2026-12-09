"""🔁️ Independent oracle of the replacement booking: a worker that replaces one that a heap of H megabytes ended books at least the grant G with H*headroom <= G*share (G = ceil(H*headroom/share)), never a warm peak; a first worker (H = 0) books what it measured."""
import json,sys
def ceil_div(a,b):
    return -(-a//b)
doc=json.load(sys.stdin)
p=doc["policy"]
out=[]
for row in doc["cases"]:
    h=row["heap"]
    if h<=0:
        out.append([row["warm"],row["measured"],0]);continue
    wanted=ceil_div(h*p["needHeadroomBasisPoints"],10000)
    floor=ceil_div(wanted*10000,p["grantHeapShareBasisPoints"])
    out.append([False,max(row["measured"],floor),floor])
print(json.dumps(out))

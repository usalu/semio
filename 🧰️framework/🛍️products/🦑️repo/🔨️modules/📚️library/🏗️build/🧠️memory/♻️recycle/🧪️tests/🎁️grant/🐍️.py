import json,math,sys
policy=json.load(sys.stdin)
out=[]
for case in policy["cases"]:
    p=policy["policy"];grant=case.get("granted");host=case.get("host")
    if grant is not None and grant>0:
        out.append(max(p["minimumHeapMegabytes"],math.floor(grant*p["grantShareBasisPoints"]/10000)))
    elif host is not None and host>0:
        out.append(min(p["heapMegabytes"],max(p["minimumHeapMegabytes"],math.floor(host*p["heapShareBasisPoints"]/10000))))
    else:
        out.append(p["heapMegabytes"])
print(json.dumps(out))

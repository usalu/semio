import hashlib,json,sys
"""Independent recomputation of the sweep sharding: owner = highest sha256(unit NUL origin) among the idle machines, and the compiler job count from the memory cap. Reads cases from argv[1], prints one JSON array."""
def owner(unit,origins):
    best,top=None,""
    for origin in origins:
        weight=hashlib.sha256((unit+"\0"+origin).encode("utf8")).hexdigest()
        if weight>top: best,top=origin,weight
    return best
def jobs(available,cap,reserve,ceiling,maximum):
    if available is None: return 1
    return max(1,min(maximum,int(min(cap,available-reserve)//ceiling)))
out=[]
for case in json.load(open(sys.argv[1])):
    out.append(owner(case["unit"],case["origins"]) if case["kind"]=="owner" else jobs(case["available"],case["cap"],case["reserve"],case["ceiling"],case["maximum"]))
print(json.dumps(out))

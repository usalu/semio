import json,sys
f=json.load(open(sys.argv[1],encoding='utf8'))
seen=False;last=None
for i,s in enumerate(f["steps"]):
    t=s["tool"];exp=[]
    if seen and t!=last: exp=[{"from":last,"to":t}]
    seen=True;last=t
    assert exp==s["expected"],(i,exp,s["expected"])
    assert len(s["expected"])<=1
print("ok",len(f["steps"]),"steps")

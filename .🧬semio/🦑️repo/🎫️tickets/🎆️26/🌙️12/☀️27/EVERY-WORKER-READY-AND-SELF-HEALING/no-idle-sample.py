"""Read-only samples of the workers' replicated records (host, memory guard, grants, serving, ready), one JSON line per worker per sample. Arguments: out.jsonl, samples, seconds between."""
import json,sys,time
S="/Users/Shared/semio-store/v1/origins/"
def read(w,n):
    try: return json.load(open(S+w+"/"+n+".json"))
    except Exception: return None
for i in range(int(sys.argv[2])):
    with open(sys.argv[1],"a") as out:
        for n in range(1,23):
            w="g1-m%02d"%n
            out.write(json.dumps(dict(sample=i,atMs=int(time.time()*1000),worker=w,**{k:read(w,k) for k in("host","memory","grants","serving","pool")},ready={k:(read(w,"ready") or {}).get(k) for k in("state","ready","updatedMs")}))+"\n")
    if i+1<int(sys.argv[2]): time.sleep(float(sys.argv[3]))

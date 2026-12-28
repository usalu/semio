"""Counts the workers that serve, from their records in the store, every minute: a line when the number changes and one when fewer than 13 serve for more than 30 minutes. Runs until `STOP-SERVING-WATCH` exists in the generated folder."""
import json,os,time
T=os.path.dirname(os.path.abspath(__file__))+"/🗑️generated/";O="/Users/Shared/semio-store/v1/origins/";last=None;since=None;told=False
while not os.path.exists(T+"STOP-SERVING-WATCH"):
    S,P=[],[]
    for i in range(1,23):
        m=f"g1-m{i:02}"
        try: v=json.load(open(O+m+"/serving.json"));h=json.load(open(O+m+"/host.json"))
        except Exception: continue
        if time.time()-h["atMs"]/1000<3600 and time.time()-v["updatedMs"]/1000<3600 and v["verdict"]["serves"]: (S if v["verdict"]["reason"]=="sealed" else P).append(m[3:])
    k=(tuple(S),tuple(P));n=len(S)+len(P)
    if k!=last: print(time.strftime("%T"),"serving",n,"| current",len(S),*S,"| previous",len(P),*P,flush=True);last=k
    if n<13: since=since or time.time()
    else: since=None;told=False
    if since and not told and time.time()-since>1800: print(time.strftime("%T"),"SERVING BELOW 13 for 30 minutes:",n,flush=True);told=True
    time.sleep(60)

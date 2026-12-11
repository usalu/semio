import json,glob,time,sys
want=sys.argv[1]
t0=time.time()
while time.time()-t0<float(sys.argv[2]):
    ok=[]
    for d in glob.glob("/Users/Shared/semio-store/v1/origins/*/attest.json"):
        try: a=json.load(open(d))
        except Exception: continue
        if a.get("code","").startswith(want) and a["originId"]!="g1-server" and time.time()-a["wallMs"]/1000<120: ok.append((a["originId"],"localGit" in a,a.get("queue",{}).get("incoming")))
    if ok: print(int(time.time()-t0),ok); break
    time.sleep(15)
else: print("none after",sys.argv[2])

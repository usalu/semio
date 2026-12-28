import json,glob,os
b=os.path.join(os.path.dirname(os.path.abspath(__file__)),"🗑️generated","w")
for p in sorted(glob.glob(b+"/*-status.txt")):
    m=os.path.basename(p)[:3]
    try: s=json.loads(open(p).read())["result"]
    except Exception: print(m,"unreadable"); continue
    bo=s.get("boot") or {}; f=bo.get("facts") or {}; st=bo.get("state") or {}; sy=f.get("sync"); be=f.get("beat") or {}
    att=None
    try: att=json.load(open(f"/Users/Shared/semio-store/v1/origins/g1-{m}/attest.json"))
    except Exception: pass
    print(m,"free",s["diskFreeBytes"]//2**30,"floor",(s.get("disk") or {}).get("floorBytes",0)//2**30,"src",st.get("source"),"code",(f.get("health") or {}).get("code"),"sync",None if not sy else (sy.get("enabled"),sy.get("intent"),f"{sy['ageMs']/36e5:.1f}h"),"step",be.get("step"),"rebase",f.get("resync"),"journal",(f.get("journal") or {}).get("bytes"),"ground",(att or {}).get("publishGround"),"lost",(f.get("lost") or {}).get("rounds"))

"""🫀 How long ago each machine of the fleet last attested in the store. Reads only. Known silent since days: g1-m04, m05, m09, m13, m19."""
import json,os,time
b="/Users/Shared/semio-store/v1/origins/";now=time.time()*1000;silent={"g1-m04","g1-m05","g1-m09","g1-m13","g1-m19"};late=[]
for o in sorted(n for n in os.listdir(b) if n.startswith("g1-") and n not in silent):
    try:s=(now-json.load(open(b+o+"/attest.json"))["wallMs"])/1000
    except (OSError,ValueError,KeyError):s=float("inf")
    if s>300:late.append(o)
    print(f"{o:10} {s:8.0f} s ago"+("   LATE / SPAET" if s>300 else ""))
print("ALL BACK / ALLE ZURUECK" if not late else "still missing / fehlen noch: "+", ".join(late))

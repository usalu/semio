"""📥️ A Mac whose free disk falls below 2 GiB plus 1 % of its disk lays no arriving file any more and goes on sending (rule `apply-guard` of the sync, told by change-sets on 2 January 2027). Rings when a sending Mac falls below 8 GB, when it crosses its own line, or when more than <waiting> files wait for it (`expected` minus `files` in `attest.json`; "for the checkout" is `queue.checkout`, the part that is no git object). Each reason once per Mac; `--known=` names Macs already told. Store only, every 30 seconds. `once` prints the table. Usage: stops-receiving-bell.py <hours> <waiting> [--known=g1-m01,…] <g1-m07> … | once"""
import json,sys,time
S="/Users/Shared/semio-store/v1/origins/";A=[a for a in sys.argv[1:] if not a.startswith("--")];known=set(next((a[8:] for a in sys.argv if a.startswith("--known=")),"").split(","))
def look(m):
    h=json.load(open(S+m+"/host.json"));a=json.load(open(S+m+"/attest.json"));f=h["disk"]["freeBytes"];line=2*2**30+(h["disk"].get("totalBytes") or h["disk"].get("volumeBytes") or 228e9)/100
    return f/1e9,line/1e9,(a.get("expected") or 0)-(a.get("files") or 0),(a.get("queue") or {}).get("checkout"),time.time()-h["atMs"]/1000
if A==["once"]:
    for m in("g1-m01","g1-m07","g1-m10","g1-m14","g1-m15","g1-m16","g1-m18"):f,l,w,c,age=look(m);print(m,f"{f:.1f} GB free, line {l:.2f}, {w} files wait, {c} for the checkout, record {age:.0f} s old",*(["LAYS NOTHING"] if f<l else []))
    sys.exit()
end=time.time()+float(A[0])*3600
while time.time()<end:
    for m in A[2:]:
        try:f,l,w,c,age=look(m)
        except (OSError,ValueError,KeyError):continue
        if age>900 or m in known:continue
        why="lays nothing any more" if f<l else "below 8 GB" if f<8 else f"{w} files wait" if w>float(A[1]) else None
        if why:print(time.strftime("%T"),"RING",m,why,f"| {f:.1f} GB free, its line {l:.2f}, {w} files wait, {c} for the checkout",flush=True);sys.exit(0)
    time.sleep(30)

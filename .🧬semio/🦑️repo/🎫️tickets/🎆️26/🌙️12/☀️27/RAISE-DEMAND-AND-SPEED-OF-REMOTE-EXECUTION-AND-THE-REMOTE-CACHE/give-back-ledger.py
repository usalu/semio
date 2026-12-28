"""📒️ Every try of the image give-back that the machines published since the landing of 28 December 05:20:46, with what it won or cost, and the machines whose clean-up spoke of images without a try. Read only, from the signed results in the store. Usage: python3 -I give-back-ledger.py"""
import glob,json,os,re,time
b="/Users/Shared/semio-store/v1/origins/";unit={"B":1,"KiB":2**10,"MiB":2**20,"GiB":2**30};since=time.mktime((2026,12,28,5,20,46,0,0,-1));seen=set();cost=won=0
size=lambda t:float(t.split()[0])*unit[t.split()[1]]
for p in sorted(glob.glob(b+"g1-*/collect-result-*.json"),key=os.path.getmtime):
    if os.path.getmtime(p)<since:continue
    try:j=json.load(open(p))["result"]
    except Exception:continue
    if j.get("dryRun") or j["startedAtMs"]/1000<since:continue
    for c in j["classes"]:
        L=[k["path"] for k in c.get("keptItems",[]) if str(k.get("path","")).startswith("Image ")]
        at=time.strftime("%H:%M",time.localtime(j["startedAtMs"]/1000))
        for l in L:
            m=re.match(r"Image (\S+) before -> after: file ([\d.]+ \w+) -> ([\d.]+ \w+), used inside ([\d.]+ \w+) -> [\d.]+ \w+",l)
            if m:
                d=size(m[3])-size(m[2]);seen.add(j["origin"]);cost+=max(d,0);won+=max(-d,0);print(at,j["origin"],m[1],m[2],"->",m[3],"used",m[4],f"file {d/2**20:+.0f} MiB")
            elif re.search(r"no effect|not worth|gave nothing|busy|waits for it",l):print(at,j["origin"],"   ",l[:160])
print(f"machines with a try: {sorted(seen)}; files grew by {cost/2**20:.0f} MiB, shrank by {won/2**20:.0f} MiB in all")

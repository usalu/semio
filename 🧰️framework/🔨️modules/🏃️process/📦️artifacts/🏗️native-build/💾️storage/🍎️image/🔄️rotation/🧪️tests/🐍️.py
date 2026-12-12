"""🔄️ Independent oracle of the image rotation rules: the verdict of an image and the split of a wanted capacity into images within the cap, written from the rule text with the standard library only."""
import json,sys
GIB=1<<30
CAPS={"darwin":32*GIB,"linux":128*GIB,"win32":64*GIB}
MIN_SLACK=GIB;PERCENT=10;ALIGN=GIB
def floor(allocated):
    return max(MIN_SLACK,-(-allocated*PERCENT//100))
def verdict(c):
    cap=CAPS.get(c["platform"],0)
    used=c.get("usedBytes")
    if cap==0 or used is None or c["allocatedBytes"]-used<floor(c["allocatedBytes"]):
        return "keep"
    if c["capacityBytes"]<=cap:
        return "kick"
    return "drain" if c["hostFreeBytes"]<c["hostReserveBytes"] else "rotate"
def split(platform,want):
    cap=CAPS.get(platform,0)//ALIGN*ALIGN
    if cap<ALIGN or want<=0:
        return []
    count=-(-want//cap)
    share=min(cap,-(-(-(-want//count))//ALIGN)*ALIGN)
    return [share]*count
IMAGE_MAX=(1200,4*GIB,128*GIB)
HOST_GROWTH_MAX=128*GIB
BLOCKERS={"empty":"none","persistent-state":"relocate-state","foreign-charge":"release-foreign-charge","incomplete-charge":"settle-charge","unreadable":"inspect-journal"}
def scaled(volume):
    basis,low,high=IMAGE_MAX
    return high if volume is None or volume<=0 else min(high,max(low,volume*basis//10000))
def ceiling(platform,verdict,volume):
    cap=CAPS.get(platform,0)
    if cap==0:
        return None
    if volume is not None:
        cap=min(cap,scaled(volume))
    return max(cap,min(HOST_GROWTH_MAX,scaled(volume))) if verdict in("admitted","lane-charges") else cap
def plan(c):
    action=verdict(c)
    if action in("rotate","drain") and c["journal"] not in("admitted","lane-charges"):
        return {"action":"blocked","blocker":BLOCKERS[c["journal"]]}
    return {"action":action,"blocker":"none"}
corpus=json.load(open(sys.argv[1]))
print(json.dumps({"verdicts":[verdict(c) for c in corpus["cases"]],"splits":[split(s["platform"],s["wantBytes"]) for s in corpus["splits"]],"ceilings":[ceiling(g["platform"],g["verdict"],g.get("volumeBytes")) for g in corpus["growth"]],"plans":[plan(c) for c in corpus["plans"]]}))

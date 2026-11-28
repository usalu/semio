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
corpus=json.load(open(sys.argv[1]))
print(json.dumps({"verdicts":[verdict(c) for c in corpus["cases"]],"splits":[split(s["platform"],s["wantBytes"]) for s in corpus["splits"]]}))

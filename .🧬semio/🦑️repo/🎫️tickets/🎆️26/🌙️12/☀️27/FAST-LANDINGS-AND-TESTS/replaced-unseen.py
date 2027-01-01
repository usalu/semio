#!/usr/bin/env python3
"""🫥️ replaced-unseen.py <stage.json>: a yes for files nobody could read (`ownTextsUnaskedAllowed`) is not enough on a Mac that only receives: there an own text is replaced whole by the arriving one, never joined (change-sets, four of four, 1 January 2027, 06:57). Such a Mac passes only when `"ownTextsReplacedKnown"` names it too, that is when its author knows or the coordinating session has said yes to exactly the replacement. Exit 0: nothing of the kind; 1: named, still held.
@see own-texts.py"""
import json,sys,time
STORE="/Users/Shared/semio-store/v1/origins/"
RESET={"g1-m02","g1-m08","g1-m12","g1-m22"}
def receives(mac,now=None,read=None):
    """📥️ Whether a Mac only receives at this moment: an open reset (no field shows it, so those stay named), a ground that is not "ok", a report older than 30 minutes or none."""
    try:
        d=(read or(lambda m:json.load(open(STORE+m+"/attest.json",encoding="utf8"))))(mac)
        return mac in RESET or d.get("publishGround")!="ok" or (now or time.time())-d["wallMs"]/1000>1800
    except(OSError,ValueError,KeyError,TypeError):return True
def unseen(stage,only=receives):
    """🔎 The receive-only Macs whose unread files are allowed, but whose replacement nobody has agreed to."""
    return sorted(m for m in {x.split(":")[0] for x in stage.get("ownTextsUnaskedAllowed",[])}-set(stage.get("ownTextsReplacedKnown",[])) if only(m))
if __name__=="__main__":
    if sys.argv[1:]==["test"]:
        fixed=lambda m:m in("g1-m17","g1-m20");real=unseen;unseen=lambda s:real(s,fixed)
        row=lambda **k:(lambda m:{"publishGround":"ok","wallMs":1e6,**k})
        assert not receives("g1-m10",1100,row()) and receives("g1-m10",1100,row(publishGround="unsealed")) and receives("g1-m10",2900,row()) and receives("g1-m08",1100,row()) and receives("g1-m10",1100,lambda m:{})
        assert unseen({})==[] and unseen({"ownTextsUnaskedAllowed":["g1-m07:a","g1-m10"]})==[]
        assert unseen({"ownTextsUnaskedAllowed":["g1-m17:a","g1-m07:a","g1-m20"]})==["g1-m17","g1-m20"]
        assert unseen({"ownTextsUnaskedAllowed":["g1-m17:a","g1-m20"],"ownTextsReplacedKnown":["g1-m17"]})==["g1-m20"]
        print("all good");sys.exit()
    left=unseen(json.load(open(sys.argv[1],encoding="utf8")))
    print("UNREAD AND REPLACED WHOLE THERE:"," ".join(left)) if left else None
    sys.exit(bool(left))

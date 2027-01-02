#!/usr/bin/env python3
"""⏻️ still-off.py | test: before every landing: none of the Macs that only receive, nor g1-m21, may run its sync again unseen. One `status` each, all at the same time, thirty seconds (coordinating session, 2 January 2027, 05:20; before that, since 1 January 07:04, silence stopped a landing too). Off, or silent while the last "off" is younger than a day: goes on. On, or silent for longer: exit 1.
@see sync_off.py, macs.py"""
import os,sys,time
def judge(rests,says):
    """🚦️ Those off by their word, the silent ones that still count, those that stop."""
    return [m for m in rests if rests[m] is True and says.get(m) is True],[m for m in rests if rests[m] is True and says.get(m) is not True],[m for m in rests if rests[m] is not True]
if __name__=="__main__":
    if sys.argv[1:]==["test"]:assert judge({"a":True,"b":True,"c":False,"d":None},{"a":True,"b":None,"c":False,"d":None})==(["a"],["b"],["c","d"]);print("all good");sys.exit()
    sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));import json,macs,sync_off
    r=sync_off.rests(list(macs.OFF));book=json.load(open(sync_off.NOW,encoding="utf8"));o,q,bad=judge(r,{m:book[m]["says"] for m in r})
    print(time.strftime("%T"),"off:",*o,"| silent, off less than a day ago:",*(q or ["nobody"]),"| ON, OR SILENT FOR LONGER:",*(bad or ["nobody"]));sys.exit(bool(bad))

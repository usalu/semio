#!/usr/bin/env python3
"""⏻️ still-off.py: before every landing (coordinating session, 1 January 2027, 07:04): none of the nine Macs that only receive may run its sync again unseen. Each that says "off" is remembered in `seen-off.json`; one remembered as off that runs again, or does not say, stops the landing (exit 1). One that was never off yet is only named.
@see sync_off.py"""
import json,os,sys,time,concurrent.futures as cf,importlib.util
NINE=["m02","m03","m06","m08","m11","m12","m17","m20","m22"];H=os.path.dirname(os.path.abspath(__file__));SEEN=H+"/seen-off.json"
def judge(says,seen):
    """🚦️ The newly remembered ones, those back on or silent, those never off yet."""
    return {m for m in says if says[m] is True},[m for m in says if m in seen and says[m] is not True],[m for m in says if m not in seen and says[m] is not True]
if __name__=="__main__":
    if sys.argv[1:]==["test"]:
        assert judge({"a":True,"b":False,"c":None,"d":False},{"b","c"})==({"a"},["b","c"],["d"]);print("all good");sys.exit()
    s=importlib.util.spec_from_file_location("o",H+"/sync_off.py");o=importlib.util.module_from_spec(s);s.loader.exec_module(o)
    with cf.ThreadPoolExecutor(3) as e:says=dict(zip(NINE,e.map(o.off,NINE)))
    seen=set(json.load(open(SEEN))) if os.path.isfile(SEEN) else set();new,back,never=judge(says,seen);json.dump(sorted(seen|new),open(SEEN,"w"))
    print(time.strftime("%T"),"off:",*sorted(new),"| still running, never off:",*(never or ["nobody"]),"| BACK ON OR SILENT:",*(back or ["nobody"]));sys.exit(bool(back))

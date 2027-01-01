#!/usr/bin/env python3
"""⏳️ when-calm-or-at.py <HH:MM> | --test: waits until g1-m15, m18 and m21 have each published in under 120 s in EACH of their last three rounds, by a record not older than three minutes, or until the time of day, whichever comes first; says which. For work of ours that may not press on people at their Macs but must not wait for ever (coordinating session, 1 January, 06:16)."""
import json,os,sys,time
F=os.path.expanduser("~/.local/share/semio/slow-rounds.json");M=("g1-m15","g1-m18","g1-m21")
def calm(d,now):
    try:return now-d["at"]<180 and all(len(d["rounds"][m])>=3 and all(r["publish"]<120 for r in d["rounds"][m][-3:]) for m in M)
    except (KeyError,TypeError):return False
def test():
    r=lambda *a:[{"publish":x} for x in a];g={"at":1000,"rounds":{"g1-m15":r(300,90,80,100),"g1-m18":r(0,0,0),"g1-m21":r(119,118,1)}};assert calm(g,1100) and not calm(g,1300)
    g["rounds"]["g1-m21"]=r(1,1,120);assert not calm(g,1100);g["rounds"]["g1-m21"]=r(1,1);assert not calm(g,1100) and not calm({},0);print("passes")
def main(at):
    h,m=map(int,at.split(":"));t=time.localtime();end=time.mktime((t.tm_year,t.tm_mon,t.tm_mday,h,m,0,0,0,-1))
    while time.time()<end:
        try:d=json.load(open(F,encoding="utf8"))
        except (OSError,ValueError):d={}
        if calm(d,time.time()):print(time.strftime("%T"),"CALM",{k:[round(r["publish"]) for r in v[-3:]] for k,v in d["rounds"].items()},flush=True);return
        time.sleep(20)
    print(time.strftime("%T"),"IT IS",at,flush=True)
if __name__=="__main__":test() if sys.argv[1:]==["--test"] else main(sys.argv[1])

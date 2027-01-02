#!/usr/bin/env python3
"""🛎️ line-bell.py [hours] | once | test: says when the light test line stands still, paused or not: a run waits for more than two hours and for half an hour no shared turn has begun or ended. Ends with exit 1 at the first ring, so that whoever started it in the background is woken. From 31 December to 2 January 2027 38 runs waited behind a pause, and nobody heard it (coordinating session, 2 January 2027, 03:58).
@see light-keeper.py"""
import glob,importlib.util,os,sys,time
T=os.path.dirname(os.path.abspath(__file__));OLD=7200;STILL=1800
def rings(added,moved,now):
    """🔔️ added: since when each waiting run waits; moved: when the line moved last. The hours of the oldest one, or None."""
    o=min(added,default=None);return None if o is None or now-o<=OLD or now-moved<=STILL else (now-o)/3600
def look():
    s=importlib.util.spec_from_file_location("k",T+"/light-keeper.py");k=importlib.util.module_from_spec(s);s.loader.exec_module(k)
    w=[j["added"] for j in k.jobs() if k.state(j)=="waits"];moved=max([os.path.getmtime(p) for p in glob.glob(k.B+"*.json")+glob.glob(k.B+"*.log")+glob.glob(k.J+"*.result")],default=0);return w,moved,os.path.exists(k.D+"/quiet")
def said():
    w,m,q=look();h=rings(w,m,time.time());return None if h is None else f"THE TEST LINE STANDS: {len(w)} runs wait, the oldest for {h:.0f} h; last moved {time.strftime('%d %b %H:%M',time.localtime(m))}; "+("paused on purpose (light-turns/quiet): ask the coordinating session whether that still holds" if q else "not paused: see light-turns/keeper.log and hub-calm.py")
def test():
    n=1e6;assert rings([],0,n) is None and rings([n-7100],0,n) is None and rings([n-7300],n-1700,n) is None and round(rings([n-7300,n-5],n-1900,n),1)==2.0;print("all good")
if __name__=="__main__":
    a=sys.argv[1:]
    if a==["test"]:test();sys.exit()
    end=time.time()+(0 if a==["once"] else float((a or ["10"])[0])*3600)
    while True:
        r=said()
        if r:print(time.strftime("%T"),r);sys.exit(1)
        if time.time()>=end:print(time.strftime("%T"),"the line moves, or nothing waits long");sys.exit()
        time.sleep(300)

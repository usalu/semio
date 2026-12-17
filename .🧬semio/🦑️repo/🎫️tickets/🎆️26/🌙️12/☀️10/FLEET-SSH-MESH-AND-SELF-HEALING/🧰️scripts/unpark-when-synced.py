#!/usr/bin/env python3
"""Lifts the park record of an origin once it runs new native code and has caught up (incoming queue of at most 100 events) (the lift gate of `unparkV1`: the origin must advertise protocol 4; the native daemon writes `protocol.json` only when it publishes, which a parked daemon never does, so the file is written here for a daemon whose binary is verified to be protocol 4). Usage: unpark-when-synced.py STORE OLDPREFIX MINUTES ORIGIN..."""
import json,os,sys,time
store,old,minutes=sys.argv[1],sys.argv[2],float(sys.argv[3]);origins=sys.argv[4:]
end=time.time()+minutes*60;done=set()
def log(*a): print(time.strftime("%H:%M:%S"),*a,flush=True)
def atomic(path,body):
    t=f"{path}.heal-{os.getpid()}.tmp";open(t,"w").write(body);os.rename(t,path)
while time.time()<end and len(done)<len(origins):
    for o in origins:
        if o in done: continue
        d=os.path.join(store,"v1","origins",o)
        try: a=json.load(open(os.path.join(d,"attest.json")))
        except Exception: continue
        if a["code"].startswith(old) or a.get("queue",{}).get("incoming",10**9)>100 or time.time()*1000-a["wallMs"]>60000: continue
        try: p=json.load(open(os.path.join(d,"protocol.json"))).get("protocol",0)
        except Exception: p=0
        if p<4: atomic(os.path.join(d,"protocol.json"),'{"version":1,"protocol":4}');log(o,"protocol 4 advertised")
        if os.path.exists(os.path.join(d,"parked.json")): os.unlink(os.path.join(d,"parked.json"));log(o,"unparked")
        done.add(o)
    time.sleep(15)
log("end",sorted(done))

#!/usr/bin/env python3
# TEMPORARY bootstrap until the Rust daemon publishes .cache/f/replica-cut.json itself: copies the cursors of the own attestation (older than the live cut, never newer) every 2 s; stops when the daemon's own record appears (file written by another pid is not detectable, so it stops on the stop file).
import json,os,time,sys
W="/Users/ueli/Documents/semio";S="/Users/Shared/semio-store/v1/origins/g1-server/attest.json";F=W+"/.cache/f/replica-cut.json";STOP=sys.argv[1]
while not os.path.exists(STOP):
    try:
        a=json.load(open(S));rec={"version":1,"origin":"g1-server","wallMs":int(time.time()*1000),"cursors":a["cursors"]}
        t=F+".boot.tmp";open(t,"w").write(json.dumps(rec));os.rename(t,F)
    except Exception as e: pass
    time.sleep(2)

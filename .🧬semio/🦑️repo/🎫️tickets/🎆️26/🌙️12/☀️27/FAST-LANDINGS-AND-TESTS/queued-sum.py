#!/usr/bin/env python3
"""🎟️ queued-sum.py <stage>: does the waiting run in the light line still belong to the stage's present text? Prints when it was added and whether a file of the stage is younger. Changes nothing."""
import json,os,sys,time
S=os.path.expanduser("~/.local/share/semio/");J=S+"light-turns/jobs/";n=sys.argv[1].removesuffix("-stage")+"-stage"
young=max((os.path.getmtime(os.path.join(r,f)),os.path.join(r,f)) for r,_,fs in os.walk(S+n) for f in fs)
for f in sorted(os.listdir(J)):
    if f.startswith(n) and f.endswith(".json"):
        d=json.load(open(J+f,encoding="utf8"));print(f,"added",time.strftime("%T",time.localtime(d["added"])),"| youngest file of the stage",time.strftime("%T",time.localtime(young[0])),young[1][-70:],"|","STILL FITS" if young[0]<=d["added"] else "THE STAGE IS YOUNGER")

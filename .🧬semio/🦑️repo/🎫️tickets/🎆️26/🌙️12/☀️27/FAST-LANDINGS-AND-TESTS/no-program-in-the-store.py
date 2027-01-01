#!/usr/bin/env python3
"""📦️ no-program-in-the-store.py [hours]: says at once when a finished sync program appears in the store: anything new in `v1/native`, or a new sealed copy in `v1/bootstrap/code` whose sealed.json holds an entry `bin/repo-…` (change-sets, 1 January 2027, 08:28). That alone would start the sending syncs anew. Sealed copies without a program come after every landing and are normal. Reads names and the new sealed.json only, every 30 s."""
import os,sys,time
V="/Users/Shared/semio-store/v1/";N=V+"native";C=V+"bootstrap/code/"
def natives():return {os.path.join(a,f) for a,_,fs in os.walk(N) for f in fs}
def holds(text):
    """🔎️ Whether a sealed list names a program of its own."""
    return '"bin/repo-' in text
if __name__=="__main__":
    if sys.argv[1:]==["test"]:assert holds('{"files":{"bin/repo-darwin-aarch64":"x"}}') and not holds('{"files":{"a/bin/repo.ts":1,"bin/other":2}}');print("all good");sys.exit()
    old=natives();known={x for x in os.listdir(C) if os.path.isfile(C+x+"/sealed.json")};end=time.time()+3600*float((sys.argv[1:] or ["3"])[0]);plain=0
    while time.time()<end:
        time.sleep(30);n=natives()-old
        if n:print(time.strftime("%T"),"NEW IN v1/native:",*[x[len(V):] for x in sorted(n)[:6]]);sys.exit(1)
        for x in os.listdir(C):
            if x in known or x.startswith("."):continue
            try:t=open(C+x+"/sealed.json",encoding="utf8").read()
            except OSError:continue
            known.add(x);plain+=1
            if holds(t):print(time.strftime("%T"),"A SEALED COPY WITH A PROGRAM:",x);sys.exit(1)
    print(time.strftime("%T"),"over; no finished program; sealed copies without one:",plain)

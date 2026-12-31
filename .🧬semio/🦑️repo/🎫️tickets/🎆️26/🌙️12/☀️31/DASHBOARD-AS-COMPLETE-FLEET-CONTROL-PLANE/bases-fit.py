#!/usr/bin/env python3
"""⚓️ Does a stage still fit live? Names every file whose base is no longer live's text; the root Cargo.lock is left out, it is made anew each time. Exit 0: fits; 1: something moved. Usage from the checkout root: python3 -I bases-fit.py <stage folder>"""
import hashlib,json,os,sys
S=sys.argv[1];h=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None
bad=[p for p,b in json.load(open(S+"/stage.json"))["bases"].items() if p!="Cargo.lock" and h(p)!=b]
print("fits live" if not bad else "MOVED ON LIVE: "+", ".join(bad));sys.exit(bool(bad))

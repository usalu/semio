#!/usr/bin/env python3
"""📒️ Samples what every machine publishes about its capacity ledger (`grants.json`, `memory.json` of the group store), read-only: per machine available memory, booked, observed, the unused part of bookings and the grants behind it.
Usage: python3 -I ledger-sample.py <rounds> <seconds between> <output.jsonl>"""
import glob,json,os,sys,time
S="/Users/Shared/semio-store/v1/origins/";rounds,pause,out=int(sys.argv[1]),float(sys.argv[2]),sys.argv[3]
for r in range(rounds):
    now=time.time()*1000;rows=[]
    for f in sorted(glob.glob(S+"*/grants.json")):
        o=f.split("/")[-2]
        try:g=json.load(open(f));m=json.load(open(S+o+"/memory.json"))
        except (OSError,ValueError): continue
        if now-g["atMs"]>300000: continue
        rows.append({"origin":o,"age":round((now-g["atMs"])/1000),"available":m["host"]["availableMegabytes"],"total":m["host"]["totalMegabytes"],"level":m["level"],"foreign":m["foreign"]["megabytes"],"subjects":m["subjects"]["megabytes"],"count":g["count"],"booked":g["bookedMegabytes"],"reserved":g["reservedMegabytes"],"top":g["top"]})
    with open(out,"a") as h: h.write(json.dumps({"at":now,"rows":rows},ensure_ascii=False)+"\n")
    if r+1<rounds: time.sleep(pause)

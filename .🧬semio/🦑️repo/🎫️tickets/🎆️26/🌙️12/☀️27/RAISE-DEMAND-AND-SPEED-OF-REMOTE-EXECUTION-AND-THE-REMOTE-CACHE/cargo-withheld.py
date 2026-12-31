"""🚦️ Names the machines that withhold `cargo` in their ready record, with the reason's tail. Usage: python3 -I cargo-withheld.py [--reason]"""
import glob,json,sys,time
o=[]
for p in sorted(glob.glob("/Users/Shared/semio-store/v1/origins/g1-*/ready.json")):
    j=json.load(open(p));d=j.get("degraded") or {}
    if time.time()*1000-(j.get("updatedMs") or 0)<36e5 and "cargo" in (d.get("capabilitiesWithheld") or []):
        o.append(j["origin"]+" "+time.strftime("%T",time.localtime(j["updatedMs"]/1000)))
        if "--reason" in sys.argv:print(j["origin"],d.get("en","")[-230:])
print(time.strftime("%T"),len(o),o)

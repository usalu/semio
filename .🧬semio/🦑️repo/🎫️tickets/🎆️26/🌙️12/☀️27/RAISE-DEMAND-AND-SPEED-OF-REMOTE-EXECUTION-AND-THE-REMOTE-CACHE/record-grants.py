"""📼️ Read only: writes every new grants record of every machine (their published top grants with booked and measured memory) and the host sample beside it as one JSON line, so that bookings can be compared with real use over hours. Usage: python3 -I record-grants.py <file outside the checkout> <hours>"""
import json,os,sys,time
B="/Users/Shared/semio-store/v1/origins/";seen={};end=time.time()+float(sys.argv[2])*3600
while time.time()<end:
    with open(sys.argv[1],"a") as out:
        for o in os.listdir(B):
            try:
                g=json.load(open(B+o+"/grants.json"))
                if seen.get(o)==g["atMs"]:continue
                seen[o]=g["atMs"];h=json.load(open(B+o+"/memory.json"))["host"]
                out.write(json.dumps({"o":o,"t":g["atMs"],"n":g["count"],"b":g["bookedMegabytes"],"r":g["reservedMegabytes"],"a":h["availableMegabytes"],"s":h["swapUsedMegabytes"],"c":h["compressedMegabytes"],"g":[[x["operation"],x.get("label",""),x["priority"],x["reservedMegabytes"],x["observedMegabytes"],x["ageSeconds"],x["bookedMegabytes"]] for x in g["top"]]})+"\n")
            except (OSError,ValueError,KeyError):pass
    time.sleep(15)

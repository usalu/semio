"""🧍️ Read only: writes the processes of ours that every machine's memory guard lists (owner, memory, age, CPU seconds used so far), one JSON line per new record, so that a service whose CPU time stands still can be told from one in use. Usage: python3 -I record-subjects.py <file outside the checkout> <hours>"""
import json,os,sys,time
B="/Users/Shared/semio-store/v1/origins/";seen={};end=time.time()+float(sys.argv[2])*3600
while time.time()<end:
    with open(sys.argv[1],"a") as out:
        for o in os.listdir(B):
            try:
                m=json.load(open(B+o+"/memory.json"))
                if time.time()*1000-seen.get(o,0)<55000 or m["atMs"]<=seen.get(o,0):continue
                seen[o]=m["atMs"];out.write(json.dumps({"o":o,"t":m["atMs"],"k":{k:[v["count"],v["megabytes"]] for k,v in m["subjects"]["byKind"].items()},"p":[[x["pid"],x["kind"],x["owner"][:160],x["megabytes"],x["elapsedSeconds"],x["cpuSeconds"]] for x in m["subjects"]["top"]]},ensure_ascii=False)+"\n")
            except (OSError,ValueError,KeyError):pass
    time.sleep(15)

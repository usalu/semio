"""📸️ Appends one row with the hit rate of the fleet and the server counters to a file, to compare before and after a landing. Read only apart from that file. Usage: python3 -I hit-rate-snapshot.py <label> <file>"""
import json,os,subprocess,sys,time
os.environ["SEMIO_REPO_SELF_REINSTALL"] = "off"
label,target=sys.argv[1:];V="/Users/ueli/Documents/semio/.cache/b/p/m/fleet/cache-server/v1/counters.json"
rates=json.loads(subprocess.run(["repo","fleet","status","--json","--section=rates","--language=en"],capture_output=True,text=True,timeout=60,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"}).stdout)["sections"]["rates"];fleet=rates["fleet"]
row={"at":time.strftime("%H:%M:%S"),"label":label,"server":json.load(open(V))["groups"]["ac"]}
for index,seconds in enumerate(rates["windowsSeconds"]):
    part={key:fleet["cache.remote.ac."+key][index] for key in("hit","miss","miss.new","miss.evicted","miss.stale")}
    part["rate"]=round(100*part["hit"]/max(1,part["hit"]+part["miss"]),1);row[str(seconds)]=part
with open(target,"a") as file:file.write(json.dumps(row)+"\n")
print(row["at"],label,{key:(row[key]["rate"],row[key]["hit"]+row[key]["miss"]) for key in map(str,rates["windowsSeconds"])})

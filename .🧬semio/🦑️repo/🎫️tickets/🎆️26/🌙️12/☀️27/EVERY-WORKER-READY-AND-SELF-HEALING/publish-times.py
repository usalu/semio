"""Turn and publish times of one worker's replica from the read-only verb `log`; keeps every turn seen in a JSON lines file, so a before and after comparison has the raw values. Arguments: origin, output file."""
import json,re,subprocess,sys,os,statistics
origin,out=sys.argv[1:3]
run=subprocess.run(["repo","fleet","mesh","call",origin,"log","--json","--language=en"],capture_output=True,cwd="/Users/ueli/Documents/semio",env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"})
text=run.stdout.decode(errors="replace");rows={}
if os.path.exists(out): rows={json.loads(l)["at"]:json.loads(l) for l in open(out)}
for file in json.loads(text[text.index("{"):])["result"]["files"]:
    if file["name"]!="service": continue
    for line in file["tail"]:
        m=re.search(r'A loop turn took (\d+) ms: ([^"]*?)\.?"',line)
        if m: rows[line[:24]]={"at":line[:24],"turn":int(m[1]),**{k:int(v) for k,v in re.findall(r"(\w+)=(\d+)",m[2])}}
        m=re.search(r'Published (\d+) change.*?after (\d+) ms',line)
        if m: rows[line[:24]+"p"]={"at":line[:24]+"p","published":int(m[1]),"after":int(m[2])}
open(out,"w").writelines(json.dumps(rows[k])+"\n" for k in sorted(rows))
turns=[rows[k] for k in sorted(rows) if "turn" in rows[k]]
for r in turns[-8:]: print(r["at"],f"turn {r['turn']/1000:.0f} s, publish {r.get('publish',0)/1000:.0f} s, hot {r.get('hot',0)/1000:.1f} s, follow {r.get('follow',0)/1000:.1f} s")
if turns: print("last five publish median",round(statistics.median(r.get("publish",0) for r in turns[-5:])/1000),"s; turns known",len(turns))
print("published",[ (r["at"],r["published"]) for r in rows.values() if "published" in r][-5:])

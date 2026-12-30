"""🧾️ Checks the feature table and the time-travel witness against the outcome tables and oracles of one tree.

`<repo>/.venv/bin/python3 -I -B acceptance-expectations.py <tree>` (the live root or a `build-pause.ts --end-state` tree)
"""
import json,glob,sys,re,os,subprocess
R=sys.argv[1]; N=R+"/✏️s/🔌️plugins/📕️norm"
def at(v,p):
    for part in p.split("."):
        k,i=re.match(r"^([^\[]+)(?:\[id=([^\]]+)\])?$",part).groups(); v=v[k]
        if i: v=next(e for e in v if e["id"]==i)
    return v
bad=[]
for row in json.load(open(N+"/🧪️tests/🛣️browser-routes/🧫️fixtures/🔣️features.json"))["rows"]:
    s=glob.glob(N+f"/🗿️artifacts/*{row['id']}/🏅️standards/🔖️1/🪆️subsets/✳️any")[0]
    ap=s+f"/🧪️tests/🧫️fixtures/🧬️mutations/{row['source']}/✅apply/"
    for n,key in (("before","old"),("after","new")):
        got=at(json.load(open(ap+f"🔣️.{n}.json")),row["field"]["path"])
        if got!=row["field"][key]: bad.append((row["id"],n,got))
    cells=next((c for f in glob.glob(s+"/🧪️tests/*/🥒️.feature") for c in ([x.strip() for x in l.split("|")] for l in open(f)) if len(c)>5 and row["source"]+"/✅apply/🔣️.after.json" in c[2] and c[3]==row["infer"]["check"]),None)
    want=[row["infer"]["status"],row["infer"]["utilisation"]]
    if not cells or [cells[4],float(cells[5])]!=want: bad.append((row["id"],"table",cells and cells[4:6],want))
ran=subprocess.run([sys.executable,"-I","-B",N+"/🧪️tests/⏪️time-travel/🔮️oracle/🐍️.py"],capture_output=True,text=True)
bad+=[p for r in json.loads(ran.stdout)["rows"] for p in r["problems"]]
print(json.dumps(bad,ensure_ascii=False,indent=1))
sys.exit(1 if bad else 0)

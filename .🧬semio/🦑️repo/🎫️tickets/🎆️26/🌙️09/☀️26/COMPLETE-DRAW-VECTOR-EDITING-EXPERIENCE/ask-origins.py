"""🔭️ Lists the parent folders of absent modules on peers, three at a time, read only; prints which origin has which."""
import json,subprocess,os
from concurrent.futures import ThreadPoolExecutor
B="🧰️framework/🛍️products/💻️os/🔨️modules"
R=B+"/📺️renderer/🧑‍🎨engine"
FILES=[B+"/🏪️store/👷️worker/📮️hub-outbox/📄️page/🟦️.ts",R+"/🔮️oracles/👥️presence-scope/🟦️.ts",R+"/🧱️elements/🏛️ShellHost/📬️artifact-opening/⚖️merge-notice/🟦️.ts"]
DIRS=[d for f in FILES for d in (os.path.dirname(f),os.path.dirname(os.path.dirname(f)))]
ORIGINS="g1-m20 g1-server g1-m08 g1-m01 g1-m02 g1-m03 g1-m04 g1-m05 g1-m07 g1-m11 g1-m13 g1-m14 g1-m15 g1-m16 g1-m17 g1-m18 g1-m21 g1-m22".split()
env=dict(os.environ,SEMIO_LANGUAGE="en")
def ask(o):
    p=subprocess.run(["repo","fleet","mesh","call",o,"listing","--input="+json.dumps({"dirs":DIRS},ensure_ascii=False),"--json"],capture_output=True,text=True,env=env,timeout=240)
    try: return o,json.JSONDecoder().raw_decode(p.stdout[p.stdout.index("{"):])[0]["result"]
    except Exception: return o,{"fault":(p.stdout+p.stderr)[-200:]}
with ThreadPoolExecutor(3) as pool:
    for o,r in pool.map(ask,ORIGINS):
        if r.get("fault"): print(o,"fault",r["fault"]); continue
        rows={row["dir"]:row for row in r["rows"]}
        has=[f for f in FILES if any(e[0]=="🟦️.ts" and e[1]=="f" for e in rows.get(os.path.dirname(f),{}).get("entries",[]))]
        print(o,"HAS",has) if has else print(o,"none",{d[len(B):]:(rows.get(d,{}).get("error") or [e[0] for e in rows.get(d,{}).get("entries",[])]) for d in DIRS} if o=="g1-m20" else "")

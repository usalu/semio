"""⏱️ Alternate cold acquisitions over one held source and compare completed digests."""
from pathlib import Path as P
import os,json,statistics,subprocess
t=P(__file__).parent;g=t/"🗑️generated";r=g/"routes"
new=json.loads((r/"batch-graph-integrated.json").read_text())["path"]
old=json.loads((r/"scoped-snapshot-capture-profile-v2.json").read_text())["actor"]
rows=[]
for i in range(3):
    for label,actor in ([("retained",new),("native",new)] if i%2==0 else [("native",new),("retained",new)]):
        name=f"batch-same-actor-{i}-{label}"
        env={**os.environ,"SEMIO_REPO_PROFILE":"1","SEMIO_SCOPED_SCALAR":"1" if label=="retained" else "0","SEMIO_TOOL_SOURCE_SNAPSHOT":actor,"SEMIO_SCOPED_CAPTURE_OUTPUT":"routes/"+name+".json"}
        with (r/(name+".log")).open("wb") as stream:
            subprocess.run(["repo","--lang=en","tools","exec","--light","bun","--",t/"profile-scoped-snapshot.ts"],env=env,stdout=stream,stderr=subprocess.STDOUT,check=True)
        record=json.loads((r/(name+".json")).read_text());result=record["result"];assert result["consistent"]
        rows.append(dict(round=i,route=label,digest=result["digest"],files=result["files"],wall=record["wallMilliseconds"],copy=next(v["duration"] for v in record["profile"]["rows"] if v["phase"]=="snapshot.capture.copy")))
assert len({(x["digest"],x["files"]) for x in rows})==1
summary={route:{field:statistics.median(x[field] for x in rows if x["route"]==route) for field in ("copy","wall")} for route in ("retained","native")}
report=dict(rows=rows,median=summary)
(r/"batch-same-actor-matched.json").write_text(json.dumps(report,indent=2));print(summary)

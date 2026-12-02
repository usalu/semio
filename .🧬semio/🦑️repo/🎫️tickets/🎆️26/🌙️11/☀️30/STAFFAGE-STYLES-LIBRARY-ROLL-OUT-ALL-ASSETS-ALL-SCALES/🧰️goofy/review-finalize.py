"""🧾 Retain reviewed per-scale checks and clear this group's proof outputs."""
import json,re,sys
from pathlib import Path
w=Path(__file__).parent.parent
g=w/"🗑️generated/goofy"
chunk=json.loads((w/"🗂️queue.json").read_text())["chunks"][int(sys.argv[1])]
lines=["# Goofy "+chunk["id"],"",sys.argv[2],"","The native validator sampled the default pose and the presentation clip at 0.35 seconds at each scale. Every catalog schema passed. Reference envelopes compare Goofy with Realistic. Projections compare the styled drawing with the styled body.","","| Asset | Scale | Rest envelope | Default projection | Clip projection | Default ground | Clip ground |","|---|---:|---:|---:|---:|---:|---:|"]
outputs=[]
for slug in chunk["assets"]:
    s=slug.split("/")[-1];scale_logs=[]
    for mode in ("default","clip"):
        p=g/(s+"-"+mode+"-qa.txt");outputs.append(p);a=p.read_text();assert a.count("validators: ok")==4 and "ENVELOPE!" not in a and "SILHOUETTE!" not in a,(s,mode)
        scale_logs.append(re.split("^== ",a,flags=re.M)[1:])
    for d,c in zip(*scale_logs):
        scale=re.search(r"/ 1:(\d+)",d)[1];err=max(map(float,re.findall(r"\) ([\d.]+) %",d.split("3D envelope rest:")[1].splitlines()[0])));assert err<=25
        delta=[list(map(float,re.findall(r"3D vs 2D silhouette ([\d.]+) %",v))) for v in (d,c)];assert all(max(x,default=0)<=5 for x in delta)
        dp,cp=[f"{max(x):.1f}%" if x else "—" for x in delta];gr=[float(re.search(r"y = (-?[\d.]+) m",x)[1])*1000 or 0 for x in (d,c)]
        lines.append(f"| {s} | 1:{scale} | {err:.1f}% | {dp} | {cp} | {gr[0]:g} mm | {gr[1]:g} mm |")
    outputs.extend([g/(s+"-four-views.png"),g/"frames"/(s+".json"),g/"frames"/(s+".posed.json")])
    if not json.loads((g/"frames"/(s+".json")).read_text())["real"]["500"]["status"]=="authored":outputs.append(g/(s+"-500.png"))
assert all(p.is_file() for p in outputs)
out=w/"🧾️goofy"/(chunk["id"]+".md")
if out.exists():assert out.read_text().startswith("# Goofy "+chunk["id"]+"\n")
out.write_text("\n".join(lines)+"\n")
(g/("goofy-review-"+sys.argv[1]+".png")).unlink(missing_ok=True)
for p in outputs:p.unlink()
print(out)

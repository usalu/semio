"""📏 Record existing manga geometry checks after direct visual inspection."""
import json,re,sys
from pathlib import Path
ticket=Path(__file__).resolve().parent.parent
group=int(sys.argv[1])
out=ticket/"🗑️generated/manga"/f"astra-{group:02d}"
chunk=json.loads((ticket/"🗂️queue.json").read_text())["chunks"][group]
lines=[f"# Manga {chunk['id'].split('-',1)[1]}, chunk {group:02d}","","The table records schema and runtime validation, geometry counts and maximum envelope differences across views or axes. Clip samples use 0.35 seconds. See the visual review beneath the table.","","| Figure | Scale | Shapes (side/front/plan) | Solids | 2D envelope | 3D envelope | Rest silhouette bounds |","|---|---:|---|---:|---:|---:|---:|"]
for path in chunk["assets"]:
    n=path.split("/")[1]
    result=(out/(n+".txt")).read_text()
    assert "schema ok; issues 0" in result
    matches=0
    for row in result.splitlines():
        if not row.startswith("1:"):continue
        scale,counts,solids=re.match(r"1:(\d+): shapes ([\d/]+), solids (\d+)",row).groups()
        maxima=[max(float(x) for x in re.findall(r"([\d.]+) %",part)) for part in row.split("|")[1:4]]
        assert max(maxima)<=5
        lines.append(f"| {n} | 1:{scale} | {counts} | {solids} | {maxima[0]}% | {maxima[1]}% | {maxima[2]}% |")
        matches+=1
    body_only=out/"body-only.txt"
    if body_only.exists():
        for line in body_only.read_text().splitlines():
            slug,scale,solids,deviation=line.split()
            if slug!=n:continue
            assert float(deviation)<=5
            lines.append(f"| {n} | 1:{scale} | volume only | {solids} | — | {float(deviation):.1f}% | — |")
            matches+=1
    assert matches==4
lines.extend(["","## Pose and clip samples","",*(f"- {line}" for line in (out/"motion.txt").read_text().splitlines() if not line.startswith("[")),"",sys.argv[2]])
dest=ticket/"🧾️manga"/(chunk["id"]+".md")
assert not dest.exists()
dest.write_text("\n".join(lines)+"\n")

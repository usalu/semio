import json,re
from pathlib import Path
import sys
T=Path(__file__).resolve().parents[1]
G=T/"🗑️generated/aquarell"
K=Path("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog")
ch=sys.argv[1]
assets=next(c["assets"] for c in json.loads((T/"🗂️queue.json").read_text())["chunks"] if c["id"]==ch)
rows=[]
for asset in assets:
    slug=asset.split("/")[-1]
    d=json.loads((K/asset/"🎭️styles/aquarell/🔣️.json").read_text())["rendition"]
    raw=json.loads((K/asset/"🔣️.json").read_text())["asset"]
    for scale,body in d["volumes"].items():
        rep=d["representations"].get(scale)
        counts="/".join(str(len(rep["geometry"][v])) for v in ("elevation","front","plan")) if rep else "volume only"
        proof=(G/f"review-{slug}-{scale}.txt").read_text()
        assert "validateRendition: ok" in proof and "ENVELOPE!" not in proof and "MISMATCH!" not in proof and "axonometric axo" not in proof and "rasterising failed" not in proof,proof
        rest=re.search(r"lateral ([\d.]+%) up ([\d.]+%) ahead ([\d.]+%)",proof)
        face=[float(x) for x in re.findall(r"silhouette .*?3D vs 2D ([\d.]+)%",proof)]
        rows.append(f"| {slug} | 1:{scale} | {counts} | {len(body['body'])} | {' / '.join(rest.groups())} | {str(max(face))+'%' if face else '—'} |")
    clip=raw["presentation"]["defaultClip"]
    extra=(G/f"review-{slug}-100-{clip}.txt").read_text()
    assert "validateRendition: ok" in extra and "MISMATCH!" not in extra and "ENVELOPE!" not in extra,extra
print("\n".join(rows))

"""🎨 Stage guarded imperative path construction on the mounted renderer."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZIP_DEFLATED, ZipInfo
import json
r=Path(__file__).parent/"🗑️generated"
source=r/"draw-mounted-static-path-cache-dec13.zip"
with ZipFile(source) as z: entries={n:z.read(n) for n in z.namelist()}
manifest=json.loads((r/"editor-composed-mounted-static-path-cache-dec13.json").read_text())
path,= (n for n in entries if "📐️Canvas2dHost/🎨️paint/" in n)
s=entries[path].decode()
assert sha256(s.encode()).hexdigest()=="7b75f092c77c4bb04fe7bb0066a54949277d18c705e3c2954dc2b862b1560765"
old="""  return segments?.length ? new Path2D(pathSegmentsToSvgD(segments)) : null;"""
new="""  if (!segments?.length) return null;
  const fallback = () => new Path2D(pathSegmentsToSvgD(segments));
  if (segments[0]?.kind !== "move") return fallback();
  const safe = (value: number) => Number.isInteger(value) && Math.abs(value) <= 1_000_000;
  const path = new Path2D();
  for (const segment of segments) {
    if (segment.kind === "close") { path.closePath(); continue; }
    if (segment.kind === "arc") return fallback();
    const to = segment.to;
    if (!to || !safe(to[0]) || !safe(to[1])) return fallback();
    if (segment.kind === "move") path.moveTo(to[0], to[1]);
    else if (segment.kind === "line") path.lineTo(to[0], to[1]);
    else if (segment.kind === "quad") {
      const c = segment.ctrl;
      if (!c || !safe(c[0]) || !safe(c[1])) return fallback();
      path.quadraticCurveTo(c[0], c[1], to[0], to[1]);
    } else if (segment.kind === "cubic") {
      const a = segment.ctrl1, b = segment.ctrl2;
      if (!a || !b || !safe(a[0]) || !safe(a[1]) || !safe(b[0]) || !safe(b[1])) return fallback();
      path.bezierCurveTo(a[0], a[1], b[0], b[1], to[0], to[1]);
    } else return fallback();
  }
  return path;"""
assert s.count(old)==1
s=s.replace(old,new)
entries[path]=s.encode()
manifest[path.removeprefix("tree/")]={"body":s,"sha":sha256(s.encode()).hexdigest()}
stage=json.loads(entries["stage.json"]);stage["id"]="draw-direct-path-dec13";stage["title"]="Compile Canvas Paths Directly";entries["stage.json"]=json.dumps(stage,ensure_ascii=False).encode()
out=r/(stage["id"]+".zip")
with ZipFile(out,"w",ZIP_DEFLATED) as z:
 for n in sorted(entries): z.writestr(ZipInfo(n),entries[n],compress_type=ZIP_DEFLATED)
(r/"editor-composed-direct-path-dec13.json").write_text(json.dumps(manifest,ensure_ascii=False))
print(json.dumps({"painter":sha256(s.encode()).hexdigest(),"archive":sha256(out.read_bytes()).hexdigest()}))

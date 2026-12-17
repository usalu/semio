"""⚡ Stage a constant cosine basis over the exact admitted JPEG source."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZipFile
import difflib, json, math

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
archive=generated/"wgpu-mounted-canvas-raster-jpeg-admitted-dec13.zip"
assert sha256(archive.read_bytes()).hexdigest()=="2cea99c1ee868c2a93cd5790f76611f1c8265228e093b5c66e07bb282f6d7b56"
with ZipFile(archive) as z:
 manifest=json.loads(z.read("stage.json"))
 path,= (p for p in manifest["outputs"] if p.endswith("📸️jpeg/📥️decode/🦀️.rs"))
 body=z.read("tree/"+path)
 assert sha256(body).hexdigest()==manifest["outputs"][path]
original=body.decode()
basis="const JPEG_IDCT_COS: [[f64;8];8] = [\n"+"".join(" ["+",".join(repr(math.cos(float((2*x+1)*u)*math.pi/16.0)) for u in range(8))+"],\n" for x in range(8))+"];\n"
marker="fn transform_step(&mut self)->Result<u64,JpegDecodeError>{"
assert original.count(marker)==1
candidate=original.replace(marker,basis+" "+marker)
for axis in "xy":
 old=f"((2*{axis}+1)as f64*u as f64*std::f64::consts::PI/16.).cos()"
 new=f"Self::JPEG_IDCT_COS[{axis}][u]"
 assert candidate.count(old)==1
 candidate=candidate.replace(old,new)
patch="".join(difflib.unified_diff(original.splitlines(True),candidate.splitlines(True),fromfile="a/"+path,tofile="b/"+path))
(ticket/"jpeg-idct-basis-dec13.guarded.patch").write_text(patch)
out=generated/"jpeg-idct-basis";out.mkdir(exist_ok=True)
(out/"candidate.rs").write_text(candidate)
print("base",sha256(body).hexdigest(),"candidate",sha256(candidate.encode()).hexdigest(),"path",path)

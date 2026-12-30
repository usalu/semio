from pathlib import Path
import subprocess
import sys
import tempfile
import ast
import json
import math
import struct
from PIL import Image

ticket=Path(__file__).parent
sample=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🖼️page-picture/🦀️.rs").read_text()
coords=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧭️geometry/🧭️coordinates/🦀️.rs").read_text()
def extract(text,name):
    start=text.index("fn "+name+"(")
    op=text.index("{",start)
    depth=0
    for i in range(op,len(text)):
        if text[i]=="{":depth+=1
        if text[i]=="}":
            depth-=1
            if depth==0:return text[start:i+1]
    raise AssertionError(name)
source=(ticket/"pdf-sample-diagonal-driver.rs").read_text()
source=source.replace("__ACTUAL_APPLY__",extract(coords,"apply"))
baseline=(ticket/"pdf-sample-baseline.rs").read_text().strip()
assert extract(sample,"sample_image")==baseline
assert "sample_image_diagonal(image, self.size, self.opacity, self.inverse[1] == 0.0 && self.inverse[2] == 0.0" in sample
source=source.replace("__ACTUAL_SAMPLE__",baseline)
source=source.replace("__CANDIDATE__",extract(sample,"sample_image_diagonal"))
fixture=ticket/"🗑️generated"/"adam7-37x33.rgba"
with tempfile.TemporaryDirectory(prefix="sampler-",dir=ticket/"🗑️generated") as d:
    work=Path(d);rs=work/"sample.rs";rs.write_text(source)
    exe=work/("sample.exe" if sys.platform=="win32" else "sample")
    subprocess.run(["rustup","run","nightly-2026-07-20","rustc","--edition=2021","--target","wasm32-wasip2","--emit=metadata","--crate-type=lib","-A","warnings",str(rs),"-o",str(work/"sample.rmeta")],check=True)
    subprocess.run(["rustup","run","nightly-2026-07-20","rustc","--edition=2021","-C","opt-level=3","-A","warnings",str(rs),"-o",str(exe)],check=True)
    result=subprocess.run([str(exe),str(fixture)],check=True,text=True,capture_output=True)
    lines=result.stdout.splitlines()
    actual=[]
    for line in lines:
        if line.startswith("oracle="):
            value=line.removeprefix("oracle=")
            actual.append(None if value=="None" else ast.literal_eval(value.removeprefix("Some(").removesuffix(")")))
    case=json.loads((ticket/"pdf-sample-diagonal-cases.json").read_text())
    image=Image.open(ticket/"🗑️generated"/"adam7-37x33.png").convert("RGBA")
    assert image.tobytes()==fixture.read_bytes()
    def between(share,count):
        at=max(0.0,min(share*count-0.5,count-1.0));low=math.floor(at)
        return ((low,1.0-(at%1.0)),(min(low+1,count-1),at%1.0))
    def reference(x,y):
        total=[0.0]*4
        for dy in (0.125,0.375,0.625,0.875):
            for dx in (0.125,0.375,0.625,0.875):
                m=case["matrix"];px=x+dx;py=y+dy
                u=m[0]*px+m[2]*py+m[4];v=m[1]*px+m[3]*py+m[5]
                for row,down in between(v/case["imageSize"][1],case["height"]):
                    for column,across in between(u/case["imageSize"][0],case["width"]):
                        pixel=image.getpixel((column,row));alpha=(pixel[3]/255.0)*across*down
                        for channel in range(3):total[channel]+=pixel[channel]/255.0*alpha
                        total[3]+=alpha
        if not total[3]>0.0:return None
        color=[total[0]/total[3],total[1]/total[3],total[2]/total[3],total[3]/16.0*case["opacity"]]
        return [struct.unpack(">Q",struct.pack(">d",x))[0] for x in color]
    expected=[reference(x,y) for x,y in case["positions"]]
    assert expected==[None if row is None else list(map(int,row)) for row in case["expectedBits"]]
    assert actual==expected,(actual,expected)
    print("Independent Pillow/scalar reference: exact 4 boundary pixels")
    print(result.stdout,end="")

from pathlib import Path
from io import BytesIO
from PIL import Image
import fitz, subprocess
root=Path(__file__).parent
state=root/'🗑️generated'/'jpeg-extended'
exe=state/'core'
for width,height in [(1,1),(3,3),(7,7),(8,8),(9,9),(15,15),(16,16),(17,17),(17,19),(31,31),(33,33),(64,48)]:
    rgb=bytes(c for y in range(height) for x in range(width) for c in ((x*13+y*7+(x*y)%47)%256,(x*3+y*17+(x*y)%29)%256,(x*19+y*5+(x*y)%71)%256))
    image=Image.frombytes('RGB',(width,height),rgb)
    results=[];refs=[]
    for progressive in (False,True):
        buf=BytesIO();image.save(buf,format='JPEG',quality=87,subsampling=2,progressive=progressive)
        data=buf.getvalue();src=state/'witness.jpg';dst=state/'witness.rgba';src.write_bytes(data)
        run=subprocess.run([str(exe),str(src),str(dst)],capture_output=True,text=True)
        assert run.returncode == 0, (width,height,progressive,run.stderr)
        results.append(dst.read_bytes());refs.append(fitz.Pixmap(data).samples)
        Image.open(BytesIO(data)).load()
    if len(results)==2:
        diff=[(i//4%width,i//4//width,i%4,a,b) for i,(a,b) in enumerate(zip(*results)) if a!=b]
        ref=sum(a!=b for a,b in zip(*refs))
        assert not diff and ref == 0, (width,height,diff[:5],ref)
        print(width,height,'changed',len(diff),'max',max((abs(x[3]-x[4]) for x in diff),default=0),'reference',ref,'first',diff[:5])

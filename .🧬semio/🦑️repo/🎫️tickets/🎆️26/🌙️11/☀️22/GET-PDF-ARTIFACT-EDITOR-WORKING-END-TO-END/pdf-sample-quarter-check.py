from pathlib import Path
import ast,json,math,struct,subprocess,sys,tempfile
from PIL import Image

ticket=Path(__file__).parent
sample=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🖼️page-picture/🦀️.rs").read_text()
coords=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧭️geometry/🧭️coordinates/🦀️.rs").read_text()
def extract(text,name):
    start=text.index("fn "+name+"(");op=text.index("{",start);depth=0
    for i in range(op,len(text)):
        if text[i]=="{":depth+=1
        if text[i]=="}":
            depth-=1
            if depth==0:return text[start:i+1]
    raise AssertionError(name)
def replace_exact(source,old,new):
    assert source.count(old)==1,old
    return source.replace(old,new)
driver=(ticket/"pdf-sample-diagonal-driver.rs").read_text()
driver=replace_exact(driver,"__CANDIDATE__","__CANDIDATE__\n__QUARTER__")
driver=replace_exact(driver,"sample_image_diagonal(image,p.size,p.opacity,p.m[1]==0.0&&p.m[2]==0.0,source)","sample_image_quarter(image,p.size,p.opacity,p.m[1]==0.0&&p.m[2]==0.0,p.m[0]==0.0&&p.m[3]==0.0,source)")
old="""   let diag=i%4!=0;let a=rng.f(9.0);let d=rng.f(9.0);let o=if rng.n()&1==0{0.0}else{-0.0};
   let m=[a,if diag{o}else{rng.f(2.0)},if diag{-o}else{rng.f(2.0)},d,rng.f(100.0),rng.f(100.0)];"""
new="""   let kind=i%3;let a=rng.f(9.0);let d=rng.f(9.0);let o=if rng.n()&1==0{0.0}else{-0.0};
   let (b,c)=(rng.f(2.0),rng.f(2.0));let (e,f)=(rng.f(100.0),rng.f(100.0));
   let m=if kind==0{[o,a,d,-o,e,f]}else if kind==1{[a,o,-o,d,e,f]}else{[a,b,c,d,e,f]};"""
driver=replace_exact(driver,old,new)
marker=" let p=Params{m:[0.73,0.0,0.0,0.91,2.0,3.0]"
quarter_extreme=""" for a in [0.0,-0.0,1.0,-1.0,1e308,-1e308]{for d in [0.0,-0.0,1.0,-1.0,1e308,-1e308]{for scale in [1e-320,1e-300,1.0,1e300]{for size in [0.0,-0.0,1e-320,1.0,f64::INFINITY]{
  let p=Params{m:[-0.0,a,d,0.0,-0.0,0.0],x:1,y:1,sx:scale,sy:scale,left:-1.0,top:1.0,size:[size,size],opacity:1.0};
  assert_eq!(bits(run(&image,p,false)),bits(run(&image,p,true)),"quarter extreme {a} {d} {scale}");checked+=1;
 }}}}
"""
driver=replace_exact(driver,marker,quarter_extreme+" let p=Params{m:[0.0,-0.73,0.91,0.0,2.0,33.0]")
baseline=(ticket/"pdf-sample-baseline.rs").read_text().strip()
assert extract(sample,"sample_image")==baseline
assert "sample_image_diagonal(image, self.size, self.opacity, self.inverse[1] == 0.0 && self.inverse[2] == 0.0" in sample
for key,value in {"__ACTUAL_APPLY__":extract(coords,"apply"),"__ACTUAL_SAMPLE__":baseline,"__CANDIDATE__":extract(sample,"sample_image_diagonal"),"__QUARTER__":(ticket/"pdf-sample-quarter-candidate.rs").read_text()}.items():driver=replace_exact(driver,key,value)
fixture=ticket/"🗑️generated"/"adam7-37x33.rgba"
with tempfile.TemporaryDirectory(prefix="sampler-quarter-",dir=ticket/"🗑️generated") as d:
    work=Path(d);rs=work/"sample.rs";rs.write_text(driver);exe=work/("sample.exe" if sys.platform=="win32" else "sample")
    compiler=["rustup","run","nightly-2026-07-20","rustc","--edition=2021","-A","warnings"]
    subprocess.run(compiler+["--target","wasm32-wasip2","--emit=metadata","--crate-type=lib",str(rs),"-o",str(work/"sample.rmeta")],check=True)
    subprocess.run(compiler+["-C","opt-level=3",str(rs),"-o",str(exe)],check=True)
    result=subprocess.run([str(exe),str(fixture)],check=True,text=True,capture_output=True)
    actual=[]
    for line in result.stdout.splitlines():
        if line.startswith("oracle="):
            value=line.removeprefix("oracle=")
            actual.append(None if value=="None" else ast.literal_eval(value.removeprefix("Some(").removesuffix(")")))
    case=json.loads((ticket/"pdf-sample-quarter-cases.json").read_text())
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
    if "expectedBits" in case:assert expected==[None if row is None else list(map(int,row)) for row in case["expectedBits"]]
    assert actual==expected,(actual,expected)
    print("Independent Pillow/scalar reference: exact 4 rotated boundary pixels")
    print(result.stdout,end="")

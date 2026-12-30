from pathlib import Path
import json
import subprocess
import sys
import tempfile

ticket = Path(__file__).parent
page_picture = (Path(sys.argv[1])/"🖼️page-picture"/"🦀️.rs").read_text()
mask = page_picture[page_picture.index("struct Mask {"):page_picture.index("fn mask_intersects")]
picture = page_picture[page_picture.index("struct Picture {"):page_picture.index("impl Picture {")]
blend_at = page_picture.index("    fn blend(&mut self")
blend = page_picture[blend_at:page_picture.index("\n    }",blend_at)+6]
cursor_at = page_picture.index("struct BlendSpan {")
cursor_end = page_picture.index("/// ▫️", cursor_at)
candidate = page_picture[cursor_at:cursor_end]
reference = (ticket/"raster-blend-before.rs").read_text().replace("fn blend(", "fn reference_blend(")
cases = json.loads((ticket/"raster-blend-span-cases.json").read_text())
def decimal(value):
    return str(float(value))
def array(values):
    return "["+",".join(map(decimal,values))+"]"
def vec(values):
    return f"vec!{array(values)}"
def mask_value(item):
    return "Mask{" + ",".join(f"{key}:{item[key]}" for key in ("left","top","width","height")) + ",values:"+vec(item["values"])+"}"
def constant(item):
    return "None" if item is None else "Some("+array(item)+")"
def oracle(case):
    def sampled(clip,x,y):
        col=x-clip["left"]
        row=y-clip["top"]
        if 0<=col<clip["width"] and 0<=row<clip["height"]:
            return clip["values"][row*clip["width"]+col]
        return 0
    m=case["mask"]
    results=[case["destination"].copy() for i in range(case["width"]*case["height"])]
    for i,coverage in enumerate(m["values"]):
        color=case["colors"][i]
        if coverage<=0 or color is None:
            continue
        x=m["left"]+i%m["width"]
        y=m["top"]+i//m["width"]
        factor=1
        for clip in case["clips"]:
            factor*=min(sampled(clip,x,y),1)
        alpha=max(0,min(1,min(coverage,1)*factor*color[3]))
        pos=y*case["width"]+x
        pixel=results[pos]
        results[pos]=[(1-alpha)*channel+alpha*(sample*channel if case["multiply"] else sample)
                      for channel,sample in zip(pixel,color)]
    return "vec!["+",".join(map(array,results))+"]"
checks=[]
for case in cases:
    arg=[json.dumps(case["id"]),str(case["width"]),str(case["height"]),array(case["destination"]),mask_value(case["mask"]),
         "vec!["+",".join(map(mask_value,case["clips"]))+"]","vec!["+",".join(map(constant,case["colors"]))+"]",
         str(case["multiply"]).lower(),oracle(case)]
    checks.append("check("+",".join(arg)+");")
body = r'''
fn check(id:&str,width:usize,height:usize,color:[f64;3],mask:Mask,clips:Vec<Mask>,samples:Vec<Option<[f64;4]>>,multiply:bool,expected:Vec<[f64;3]>) {
    let source=|x:usize,y:usize| samples[(y-mask.top)*mask.width +x-mask.left];
    let mut baseline=Picture{width,height,pixels:vec![color;width*height]};
    baseline.blend(&mask,&clips,multiply,source);
    let mut previous=Picture{width,height,pixels:vec![color;width*height]};
    previous.reference_blend(&mask,&clips,multiply,source);
    assert_eq!(baseline.pixels,previous.pixels,"{id}");
    for (a,b) in baseline.pixels.iter().zip(&expected) {
        assert!(a.iter().zip(b).all(|(a,b)|(a-b).abs()<1e-14),"{id}");
    }
    for budget in [1,2,3,7,usize::MAX] {
        let mut picture=Picture{width,height,pixels:vec![color;width*height]};
        let mut cursor=BlendSpan::new();
        assert_eq!(cursor.advance(&mut picture,&mask,&clips,multiply,0,source),(0,mask.values.is_empty()));
        let mut traversed=0;
        loop {
            let (spent,done)=cursor.advance(&mut picture,&mask,&clips,multiply,budget,source);
            assert!(spent<=budget);
            traversed+=spent;
            if done {break;}
            assert!(spent>0);
        }
        assert_eq!(traversed,mask.values.len());
        assert_eq!(picture.pixels,baseline.pixels,"{id}");
        assert_eq!(cursor.advance(&mut picture,&mask,&clips,multiply,1,source),(0,true));
    }
}
'''
with tempfile.TemporaryDirectory(prefix="raster-blend-",dir=ticket/"🗑️generated") as folder:
    root = Path(folder)
    source = root/"span.rs"
    source.write_text("\n".join([mask,picture,"impl Picture {",blend,reference,"}",candidate,body,"fn main(){",*checks,"}"]))
    binary=root/("span.exe" if sys.platform=="win32" else "span")
    subprocess.run(["rustup","run","nightly-2026-07-20","rustc","--edition=2021",str(source),"-o",str(binary)],check=True)
    subprocess.run([str(binary)],check=True)
print(f"{len(cases)} independent alpha/multiply/clip cases matched the exact whole blend and all paced budgets")

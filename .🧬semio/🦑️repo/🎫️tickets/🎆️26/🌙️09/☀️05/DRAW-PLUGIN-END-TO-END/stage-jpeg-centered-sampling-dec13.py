"""🎨 Stage bounded centered JPEG component sampling on the admitted decoder."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZipFile
import difflib,json

ticket=Path(__file__).parent;g=ticket/"🗑️generated";archive=g/"wgpu-mounted-canvas-raster-jpeg-admitted-dec13.zip"
assert sha256(archive.read_bytes()).hexdigest()=="2cea99c1ee868c2a93cd5790f76611f1c8265228e093b5c66e07bb282f6d7b56"
with ZipFile(archive) as z:
 manifest=json.loads(z.read("stage.json"));path,=(p for p in manifest["outputs"] if p.endswith("📸️jpeg/📥️decode/🦀️.rs"));original=z.read("tree/"+path).decode();assert sha256(original.encode()).hexdigest()==manifest["outputs"][path]
helper='''fn centered_sample(c:&Component,width:usize,height:usize,hmax:usize,vmax:usize,x:usize,y:usize)->u8{
 let stride=c.cols*8;let hx=hmax==2*c.h;let vy=vmax==2*c.v;
 if !hx&&!vy{return c.samples[(y*c.v/vmax)*stride+x*c.h/hmax]}
 let w=(width*c.h).div_ceil(hmax);let h=(height*c.v).div_ceil(vmax);
 let sx=if hx{x/2}else{x*c.h/hmax};let sy=if vy{y/2}else{y*c.v/vmax};
 let nx=if hx{if x%2==0{sx.saturating_sub(1)}else{(sx+1).min(w-1)}}else{sx};
 let ny=if vy{if y%2==0{sy.saturating_sub(1)}else{(sy+1).min(h-1)}}else{sy};
 let a=u32::from(c.samples[sy*stride+sx]);let b=u32::from(c.samples[sy*stride+nx]);let d=u32::from(c.samples[ny*stride+sx]);let e=u32::from(c.samples[ny*stride+nx]);
 match (hx,vy){(true,true)=>((3*(3*a+d)+(3*b+e)+if x%2==0{8}else{7})>>4)as u8,(true,false)=>((3*a+b+if x%2==0{2}else{1})>>2)as u8,(false,true)=>((3*a+d+2)>>2)as u8,(false,false)=>a as u8}
}
'''
marker="fn invalid(message:&'static str)->JpegDecodeError"
assert original.count(marker)==1;s=original.replace(marker,helper+marker)
old='f64::from(c.samples[y*c.v/self.vmax*c.cols*8+x*c.h/self.hmax])'
new='f64::from(centered_sample(c,self.width,self.height,self.hmax,self.vmax,x,y))'
assert s.count(old)==1;s=s.replace(old,new)
old='"initialize"=>256,"transform"=>64,_=>1}}';new='"initialize"=>256,"transform"=>64,"pixels"=>self.pixel_work_demand(),_=>1}}';assert s.count(old)==1;s=s.replace(old,new)
old='"pixels"=>{self.pixel_step();Ok(1)}';new='"pixels"=>{let work=self.pixel_work_demand();self.pixel_step();Ok(work)}';assert s.count(old)==1;s=s.replace(old,new)
marker=" fn pixel_step(&mut self){"
assert s.count(marker)==1
s=s.replace(marker, ' fn pixel_work_demand(&self)->u64{if self.components[..self.component_count].iter().any(|c|self.hmax==2*c.h||self.vmax==2*c.v){16}else{1}}\n'+marker)
(ticket/"jpeg-centered-sampling-dec13.guarded.patch").write_text("".join(difflib.unified_diff(original.splitlines(True),s.splitlines(True),fromfile="a/"+path,tofile="b/"+path)))
out=g/"jpeg-centered-sampling";out.mkdir(exist_ok=True);(out/"candidate.rs").write_text(s)
print("base",sha256(original.encode()).hexdigest(),"candidate",sha256(s.encode()).hexdigest())

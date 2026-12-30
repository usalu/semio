const a=require("node:assert/strict"),f=require("node:fs"),p=require("node:path"),{spawnSync}=require("node:child_process");
const r=process.argv[2],file="🦀️.rs";
const raster=f.readFileSync(p.join(r,"🖼️page-picture",file),"utf8");
const coordinates=f.readFileSync(p.join(r,"🧭️geometry","🧭️coordinates",file),"utf8");
const sample=raster.match(/^fn sample_image\([\s\S]+?^}/m)?.[0];
const draw=raster.match(/^pub struct PageImageGeometry[\s\S]+?^impl PageImagePaint[\s\S]+?^}/m)?.[0];
const span=raster.match(/^struct BlendSpan[\s\S]+?^impl BlendSpan[\s\S]+?^}/m)?.[0];
const apply=coordinates.match(/^pub fn apply\([\s\S]+?^}/m)?.[0];
const mask=raster.slice(raster.indexOf("struct Mask {"),raster.indexOf("fn mask_intersects"));
const picture=raster.slice(raster.indexOf("struct Picture {"),raster.indexOf("/// 🖼️ A raster that"));
const kind=raster.indexOf("pub enum PageRasterError");
a.ok(sample&&draw&&span&&apply&&mask&&picture&&kind!==-1);
const old=f.readFileSync(p.join(__dirname,"raster-image-sample-baseline.rs"),"utf8");
const oldBlend=f.readFileSync(p.join(__dirname,"raster-blend-before.rs"),"utf8");
const pictureStruct=raster.match(/^struct Picture \{[\s\S]+?^}/m)?.[0];
const d=p.join(__dirname,"🗑️generated"),source=p.join(d,"raster-image-paint.rs"),exe=p.join(d,process.platform==="win32"?"raster-image-paint.exe":"raster-image-paint");
f.writeFileSync(source,`
type Point=(f64,f64);
mod semio_framework_pixels { pub struct RasterImage { pub width:u32,pub height:u32,pub pixels:Vec<u8> } }
use semio_framework_pixels::RasterImage;
${mask}
${pictureStruct}
${sample}
${apply}
${span}
pub struct PageRaster { picture:Picture }
${draw}
impl Picture {
${oldBlend}
}
fn previous(image:&RasterImage, image_width:f64, image_height:f64, opacity:f64, source:impl Fn(usize,usize,f64,f64)->Option<Point>, x:usize, y:usize)->Option<[f64;4]> {
${old}
}
fn fixture(multiply:bool) -> PageImagePaint {
    PageImageGeometry {
        mask:Mask{left:2,top:1,width:9,height:11,values:(0..9*11).map(|p|f64::from(p%5)/4.).collect()},
        clips:vec![Mask{left:3,top:1,width:6,height:9,values:(0..6*9).map(|p|f64::from(p%7)/6.).collect()}],
        inverse:[0.89,0.17,-0.05,1.08,-1.2,0.8],origin:[1.0,2.0],scale:[2.0,1.5],size:[8.0,11.0],opacity:0.73,
        multiply,span:BlendSpan::new(),
    }.with_image(RasterImage {width:5,height:7,pixels:(0..5*7*4).map(|p|((p*43+17)%256) as u8).collect()})
}
fn page()->PageRaster {PageRaster{picture:Picture{width:12,height:13,pixels:vec![[0.32,0.61,0.78];12*13]}}}
fn main(){
   for multiply in [true,false] {
      let reference=fixture(multiply);
      let mut original=page();
      let source=|x:usize,y:usize,dx:f64,dy:f64|{
          Some(apply(reference.geometry.inverse,(x as f64+dx)/reference.geometry.scale[0]+reference.geometry.origin[0],(y as f64+dy)/reference.geometry.scale[1]+reference.geometry.origin[1]))
      };
      original.picture.blend(&reference.geometry.mask,&reference.geometry.clips,multiply,|x,y|previous(&reference.image,reference.geometry.size[0],reference.geometry.size[1],reference.geometry.opacity,source,x,y));
      for budget in [1,2,7,16,16_384,usize::MAX] {
          let mut layer=fixture(multiply);
          let mut staged=page();
          assert_eq!(layer.advance(&mut staged,0),(0,false));
          let mut paid=0;
          loop {
              let (spent,done)=layer.advance(&mut staged,budget);
              assert!(spent<=budget);
              paid+=spent;
              if done{break;}
          }
          assert_eq!(paid,99);
          assert_eq!(staged.picture.pixels,original.picture.pixels);
          assert_eq!(layer.advance(&mut staged,1),(0,true));
      }
   }
   let mut turns=Vec::new();
   for _ in 0..20 {
       let mut painter=fixture(false);
       painter.geometry.mask=Mask{left:0,top:0,width:128,height:128,values:vec![0.9;16_384]};
       painter.geometry.clips.clear();
       painter.geometry.size=[128.,128.];
       let mut target=PageRaster{picture:Picture{width:128,height:128,pixels:vec![[1.;3];16_384]}};
       let start=std::time::Instant::now();
       assert_eq!(painter.advance(std::hint::black_box(&mut target),16_384),(16_384,true));
       turns.push(start.elapsed());
       std::hint::black_box(target);
   }
   turns.sort_unstable();
   println!("one 16,384-cell turn: median {:?}, maximum {:?}",turns[10],turns[19]);
   println!("12 paced surface cases matched the original affine image painter exactly");
}
`);
for(const [command,args] of [["rustup",["run","nightly-2026-07-20","rustc","--edition=2021","-O",source,"-Awarnings","-o",exe]],[exe,[]]]){
    const r=spawnSync(command,args,{stdio:"inherit"});if(r.status!==0)process.exit(r.status??1);
}

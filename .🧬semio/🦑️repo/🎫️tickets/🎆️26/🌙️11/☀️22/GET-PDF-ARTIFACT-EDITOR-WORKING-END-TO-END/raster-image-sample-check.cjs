const a=require("node:assert/strict"),f=require("node:fs"),p=require("node:path"),{spawnSync}=require("node:child_process");
const raster=f.readFileSync(p.join(process.argv[2],"🖼️page-picture","🦀️.rs"),"utf8");
const shader=raster.match(/^fn sample_image\([\s\S]+?^}/m)?.[0];
a.ok(shader,"image sampler can be called separately from layer traversal");
const baseline=f.readFileSync(p.join(__dirname,"raster-image-sample-baseline.rs"),"utf8");
const data=JSON.parse(f.readFileSync(p.join(__dirname,"raster-image-sample-cases.json"),"utf8"));
const d=p.join(__dirname,"🗑️generated"),file=p.join(d,"raster-image-sample.rs"),exe=p.join(d,process.platform==="win32"?"raster-image-sample.exe":"raster-image-sample");
const number=n=>Number.isInteger(n)?n+".0":String(n);
f.writeFileSync(file,`
type Point=(f64,f64);
mod semio_framework_pixels { pub struct RasterImage { pub width:u32,pub height:u32,pub pixels:Vec<u8> } }
use semio_framework_pixels::RasterImage;
${shader}
fn previous(image:&RasterImage, image_width:f64, image_height:f64, opacity:f64, source:impl Fn(usize,usize,f64,f64)->Option<Point>, x:usize, y:usize)->Option<[f64;4]> {
${baseline}
}
fn canonical(id:&str,image:RasterImage,position:Point,opacity:f64,expected:Option<[f64;4]>) {
    let candidate=sample_image(&image,[1.,1.],opacity,|_,_|Some(position));
    match (candidate,expected) {
        (None,None)=>{},
        (Some(c),Some(e))=>assert!(c.iter().zip(e).all(|(c,e)|(c-e).abs()<1e-12),"{id}: {c:?} vs {e:?}"),
        (c,e)=>panic!("{id}: {c:?} vs {e:?}"),
    }
}
fn main(){
    ${data.map(c=>"canonical("+JSON.stringify(c.id)+",RasterImage{width:"+c.width+",height:"+c.height+",pixels:vec!"+JSON.stringify(c.pixels)+"},("+c.source.map(number).join(",")+"),"+number(c.opacity)+","+(c.expected===null?"None":"Some(["+c.expected.map(number).join(",")+"])")+");").join("\n    ")}
    let mut random=0xfebd_7103u32;
    let mut value=|| {random^=random<<13;random^=random>>17;random^=random<<5;random};
    let image=RasterImage{width:7,height:5,pixels:(0..7*5*4).map(|_|value() as u8).collect()};
    for _ in 0..8192 {
        let opacity=f64::from(value()%101)/100.;
        let x=(value()%390) as usize;
        let y=(value()%140) as usize;
        let translate=|x:usize,y:usize,dx:f64,dy:f64|{
            Some((x as f64*.031+dx*.012+y as f64*.007, y as f64*.053+dy*.038+x as f64*.003))
        };
        let prev=previous(&image,8.,9.,opacity,translate,x,y).map(|c|c.map(f64::to_bits));
        let next=sample_image(&image,[8.,9.],opacity,|dx,dy|translate(x,y,dx,dy)).map(|c|c.map(f64::to_bits));
        assert_eq!(prev,next);
    }
    println!("5 canonical and 8192 randomized image samples matched the exact shader");
}
`.replaceAll('*.','*0.'));
for(const [command,args] of [["rustup",["run","nightly-2026-07-20","rustc","--edition=2021",file,"-Awarnings","-o",exe]],[exe,[]]]){
    const r=spawnSync(command,args,{stdio:"inherit"});if(r.status!==0)process.exit(r.status??1);
}

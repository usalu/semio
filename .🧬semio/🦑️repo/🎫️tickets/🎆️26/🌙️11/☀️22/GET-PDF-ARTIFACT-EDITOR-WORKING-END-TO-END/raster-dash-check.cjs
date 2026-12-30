const a=require("node:assert/strict"),f=require("node:fs"),p=require("node:path"),{spawnSync}=require("node:child_process");
const raster=f.readFileSync(p.join(process.argv[2],"🖼️page-picture","🦀️.rs"),"utf8");
const runs=raster.match(/^    fn runs\([\s\S]+?^    }/m)?.[0];
a.ok(runs);
const penType=raster.match(/^struct Pen \{[\s\S]+?^}/m)?.[0];
const penMethods=["outline","joint","end",...(raster.includes("fn contour_intersects(")?["contour_intersects"]:[])].map(n=>raster.match(new RegExp("^    fn "+n+"\\([\\s\\S]+?^    }","m"))?.[0]);
const helpers=["wound","disk"].map(n=>raster.match(new RegExp("^fn "+n+"\\([\\s\\S]+?^}","m"))?.[0]);
a.ok(penType&&penMethods.every(Boolean)&&helpers.every(Boolean));
const viewport=raster.includes("fn contour_intersects(");
const cov=raster.match(/^    fn coverage\([\s\S]+?^    }/m)?.[0];
const blend=raster.match(/^    fn blend\([\s\S]+?^    }/m)?.[0];
const mask=raster.slice(raster.indexOf("struct Mask {"),raster.indexOf("fn mask_intersects"));
const photo=raster.slice(raster.indexOf("struct Picture {"),raster.indexOf("impl Picture {"));
const fast=raster.match(/^fn rect_coverage[\s\S]+?^}/m)?.[0];
const cursor=raster.slice(raster.indexOf("struct BlendSpan {"),raster.indexOf("/// ▫️"));
a.ok(cov&&blend&&mask&&photo&&fast&&cursor);
const result=runs.includes("Result<Vec<Contour>, PageRasterError>");
const vectors=JSON.parse(f.readFileSync(p.join(__dirname,"raster-dash-cases.json"),"utf8"));
const canonical=vectors.filter(x=>x.expected<=4096).map(x=>"("+x.length+(Number.isInteger(x.length)?".0":"")+","+x.expected+")").join(",");
const overLimit=vectors.find(x=>x.expected>4096).length;
const d=p.join(__dirname,"🗑️generated"),source=p.join(d,"raster-dash.rs");
const executable=p.join(d,process.platform==="win32"?"raster-dash.exe":"raster-dash");
f.writeFileSync(source,`
type Point=(f64,f64);type Contour=Vec<Point>;
${raster.match(/^const DASH_LIMIT: usize = \d+;/m)[0]}
${raster.match(/^const SUBROWS: usize = \d+;/m)[0]}
${mask}
${photo}
${fast}
${cursor}
impl Picture {
${cov}
${blend}
}
${penType}
${helpers.join("\n")}
impl Pen {
${runs}
${penMethods.join("\n")}
}
fn pen(phase:f64)->Pen{Pen{dash:vec![1.0,1.0],phase,half:0.5,join:"miter".into(),cap:"butt".into(),miter_limit:10.0}}
fn main(){
   let dash_pen=pen(0.0);
   for (length, count) in [${canonical}]{
       let runs=dash_pen.runs(&[(0.,0.),(length,0.)])${result?".unwrap()":""};
       assert_eq!(runs.len(),count);
       for (i,pair) in runs.iter().enumerate(){
           let start=(2*i) as f64;
           assert_eq!(pair,&vec![(start,0.),((start+1.0).min(length),0.)],"{length}, {i}");
       }
   }
   let simple=dash_pen.outline(&[vec![(0.,0.),(5.5,0.)]]${viewport?",[0.,-1.,10.,1.]":""})${result?".unwrap()":""};
   assert_eq!(simple.len(),3);
   assert!(matches!(dash_pen.outline(&[vec![(0.,0.),(8192.25,0.)]]${viewport?",[0.,-1.,8200.,1.]":""}),Err(PageRasterError::Complexity)));
   ${viewport?'assert!(dash_pen.outline(&[vec![(0.,0.),(8192.25,0.)]],[0.,100.,20.,150.]).unwrap().is_empty()); assert_eq!(dash_pen.outline(&[vec![(0.,0.),(5.5,0.)]],[0.,0.4,10.,0.8]).unwrap().len(),3);':""}
   let mut canvas=Picture{width:8200,height:8,pixels:vec![[1.;3];8200*8]};
   let exact=dash_pen.outline(&[vec![(0.,4.),(8192.,4.)]],[0.,0.,8200.,8.]).unwrap();
   let mask=canvas.coverage(&exact,false).unwrap();
   canvas.blend(&mask,&[],false,|_,_|Some([0.,0.,0.,1.]));
   assert!(canvas.pixels[4*8200+8190][0]<0.8);
   assert_eq!(canvas.pixels[4*8200+8191][0],1.0);
   let over=dash_pen.runs(&[(0.,0.),(${overLimit},0.)]);
   ${result?"assert!(matches!(over,Err(PageRasterError::Complexity)));":"assert!(over.len()>DASH_LIMIT,\"the 4097th visible dash disappeared\");"}
   let phased=pen(1.75);
   assert_eq!(phased.runs(&[(0.,0.),(1.,0.),(3.75,0.)])${result?".unwrap()":""},vec![vec![(0.25,0.),(1.,0.),(1.25,0.)],vec![(2.25,0.),(3.25,0.)]]);
   let invalid=dash_pen.runs(&[(0.,0.),(f64::INFINITY,0.)]);
   ${result?"assert!(matches!(invalid,Err(PageRasterError::Complexity)));":"drop(invalid);"}
   println!("dash geometry, exact limit, refusal, and phase across segments passed");
}
`);
for(const [command,args] of [["rustup",["run","nightly-2026-07-20","rustc","--edition=2021",source,"-Awarnings","-o",executable]],[executable,[]]]){
    const r=spawnSync(command,args,{stdio:"inherit"});if(r.status!==0)process.exit(r.status??1);
}

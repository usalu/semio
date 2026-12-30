const a=require('node:assert/strict'),f=require('node:fs'),p=require('node:path');
const {spawnSync}=require('node:child_process');
const raster=f.readFileSync(p.join(process.argv[2],'🖼️page-picture','🦀️.rs'),'utf8');
const candidate=raster.match(/^fn flatten\([\s\S]+?^\}/m)?.[0];
a.ok(candidate);
const generated=p.join(__dirname,'🗑️generated');
const source=p.join(generated,'raster-curve.rs');
const executable=p.join(generated,process.platform==='win32'?'raster-curve.exe':'raster-curve');
const cases=JSON.parse(f.readFileSync(p.join(__dirname,'raster-curve-cases.json'),'utf8'));
const number=n=>Number.isInteger(n)?n+'.0':String(n);
const point=pair=>'('+pair.map(number).join(',')+')';
const list=points=>'&['+points.map(point).join(',')+']';
const args=candidate.includes('controls: &[Point]')?'controls':'[controls.first().copied(),controls.get(1).copied()]';
f.writeFileSync(source,`
type Point=(f64,f64);
type Contour=Vec<Point>;
#[derive(Debug)] enum PageRasterError { Capacity }
${raster.match(/^const CURVE_PIECES: usize = \d+;/m)[0]}
${candidate}
${f.readFileSync(p.join(__dirname,'raster-curve-baseline.rs'),'utf8')}
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
struct Measured;
static COUNTER: AtomicUsize=AtomicUsize::new(0);
unsafe impl GlobalAlloc for Measured {
    unsafe fn alloc(&self, layout: Layout)->*mut u8 {COUNTER.fetch_add(1,Ordering::Relaxed);unsafe{System.alloc(layout)}}
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {unsafe{System.dealloc(pointer,layout)}}
}
#[global_allocator]
static ALLOC: Measured = Measured;
fn mounted(out: &mut Contour,from:Point,controls:&[Point],to:Point,place:&dyn Fn(f64,f64)->Point) {
    flatten(out,from,${args},to,place)${candidate.includes("Result<(), PageRasterError>")?".unwrap()":""};
}
fn canonical(id:&str,from:Point,controls:&[Point],to:Point,expected:&[Point]) {
    let mut out=Vec::new();
    mounted(&mut out,from,controls,to,&|x,y|(x,y));
    assert_eq!(out,expected,"{id}");
}
fn main(){
    ${cases.map(c=>'canonical('+JSON.stringify(c.id)+','+point(c.start)+','+list(c.controls)+','+point(c.end)+','+list(c.expected)+');').join('\n    ')}
    let mut random=0xfebd_7103u32;
    let mut value=|| {random^=random<<13;random^=random>>17;random^=random<<5; f64::from(random)/987.0-1500000.0};
    let mut current=Vec::with_capacity(CURVE_PIECES);
    let mut previous=Vec::with_capacity(CURVE_PIECES);
    let mut allocations=0;
    for count in (0..4096).map(|i|i%3) {
        let start=(value(),value());
        let end=(value(),value());
        let controls=[(value(),value()),(value(),value())];
        let controls=&controls[..count];
        let place=|x:f64,y:f64|(y*1.35+x*.25,-y*.5+x*2.0);
        current.clear();
        previous.clear();
        let before=COUNTER.load(Ordering::Relaxed);
        mounted(&mut current,start,controls,end,&place);
        allocations+=COUNTER.load(Ordering::Relaxed)-before;
        previous_flatten(&mut previous,start,controls,end,&place);
        assert!(current.iter().zip(&previous).all(|(a,b)|a.0.to_bits()==b.0.to_bits()&&a.1.to_bits()==b.1.to_bits()));
        assert_eq!(current.len(),previous.len());
    }
    assert_eq!(allocations,0,"allocations after reserving contour output");
    println!("3 canonical and 4096 bitwise-equivalent curve cases; zero internal allocations");
}
`.replaceAll('*.','*0.'));
for (const [command,args] of [['rustup',['run','nightly-2026-07-20','rustc','--edition=2021','-O',source,'-o',executable]],[executable,[]]]) {
    const result=spawnSync(command,args,{stdio:'inherit'});
    if(result.status!==0)process.exit(result.status??1);
}

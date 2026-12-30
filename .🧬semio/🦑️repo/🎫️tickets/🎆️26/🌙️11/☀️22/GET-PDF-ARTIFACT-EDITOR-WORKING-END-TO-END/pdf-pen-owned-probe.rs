use std::alloc::{GlobalAlloc, Layout,System};
use std::sync::atomic::{AtomicUsize,Ordering::Relaxed};
type Point=(f64,f64);
type Contour=Vec<Point>;
const DASH_LIMIT:usize=4096;
const VISIBLE:[f64;4]=[-1e12,-1e12,1e12,1e12];
const HIDDEN:[f64;4]=[1000.,1000.,1001.,1001.];
const PAIRS:usize=8192;
static COPIES:AtomicUsize=AtomicUsize::new(0);
struct Meter;
#[global_allocator]
static ALLOC:Meter=Meter;
unsafe impl GlobalAlloc for Meter{
 unsafe fn alloc(&self, layout:Layout)->*mut u8{
  if layout.size()==PAIRS*std::mem::size_of::<Point>(){COPIES.fetch_add(1,Relaxed);}
  unsafe{System.alloc(layout)}
 }
 unsafe fn dealloc(&self, ptr:*mut u8, layout:Layout){unsafe{System.dealloc(ptr,layout)}}
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
enum PageRasterError{Capacity,Complexity}
fn as_bits(out:Result<Vec<Contour>,PageRasterError>)->Result<Vec<Vec<(u64,u64)>>,PageRasterError>{
 out.map(|polygons|polygons.into_iter().map(|polygon|polygon.into_iter().map(|(x,y)|(x.to_bits(),y.to_bits())).collect()).collect())
}
fn make(cap:&str,join:&str,dash:&[f64],phase:f64)->(old::Pen,Pen) {
 (old::Pen{half:2.,cap:cap.into(),join:join.into(),miter_limit:4.,dash:dash.into(),phase},
 Pen{half:2.,cap:cap.into(),join:join.into(),miter_limit:4.,dash:dash.into(),phase})
}
fn control(){
 let shapes=[
  vec![],
  vec![vec![(0.,0.)],vec![(10000.,10000.),(10001.,10001.)]],
  vec![vec![(2.,2.),(60.,5.),(50.,40.),(2.,2.)],vec![(0.,0.),(0.,0.),(1e-8,0.),(4.,0.),(3.,4.)]],
  vec![vec![(-5.,1.),(-5.,2.),(-1.,2.)]],
  vec![vec![(0.,0.),(100_000.,0.)]],
 ];
 for cap in ["butt","square","round"] { for join in ["bevel","miter","round"]{
  for (dash,phase) in [(&[][..],0.),(&[2.,4.],-1.),(&[0.,3.],7.),(&[7.,1.],f64::INFINITY)]{
   for shape in &shapes{
    let (old,pen)=make(cap,join,dash,phase);
    let points=shape.clone();
    assert_eq!(as_bits(old.outline(shape,VISIBLE)),as_bits(OWNED_OUTLINE));
    let points=shape.clone();
    assert_eq!(as_bits(old.outline(shape,HIDDEN)),as_bits(HIDDEN_OUTLINE));
   }
  }
 }}
}
fn main(){
 control();
    let (_,pen)=make("square","bevel",&[],0.);
    let points=vec![vec![(12.,16.),(28.,16.)]];
    println!("geometry={:?}",OWNED_OUTLINE.unwrap());
 let mut points=vec![(0.,0.);PAIRS];
 for (i,p) in points.iter_mut().enumerate(){*p=(i as f64,0.);}
 let (old,pen)=make("butt","bevel",&[],0.);
 let shape=vec![points];
 COPIES.store(0,Relaxed);
 let before=old.outline(&shape,VISIBLE);
 let copies_before=COPIES.load(Relaxed);
 let points=shape;
 COPIES.store(0,Relaxed);
 let after=OWNED_OUTLINE;
 let copies_after=COPIES.load(Relaxed);
 assert_eq!(as_bits(before),as_bits(after));
 assert_eq!(copies_before,copies_after+1);
 println!("360 separate visible/off-page shape/style comparisons passed; exact contour-sized allocation requests {copies_before} → {copies_after}");
}

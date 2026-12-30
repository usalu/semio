use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool,AtomicUsize,Ordering};
struct Meter;
static TRACK:AtomicBool=AtomicBool::new(false);
static FAIL:AtomicUsize=AtomicUsize::new(0);
fn refused()->bool{let n=FAIL.load(Ordering::Relaxed);n!=0&&FAIL.fetch_sub(1,Ordering::Relaxed)==1}
static LIVE:AtomicUsize=AtomicUsize::new(0);
static PEAK:AtomicUsize=AtomicUsize::new(0);
fn add(n:usize){let now=LIVE.fetch_add(n,Ordering::Relaxed)+n;PEAK.fetch_max(now,Ordering::Relaxed);}
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self,l:Layout)->*mut u8 {if refused(){return std::ptr::null_mut()}let p=unsafe{System.alloc(l)};if !p.is_null()&&TRACK.load(Ordering::Relaxed){add(l.size())}p}
    unsafe fn dealloc(&self,p:*mut u8,l:Layout){if TRACK.load(Ordering::Relaxed){LIVE.fetch_sub(l.size(),Ordering::Relaxed);}unsafe{System.dealloc(p,l)}}
    unsafe fn realloc(&self,p:*mut u8,l:Layout,n:usize)->*mut u8 {if refused(){return std::ptr::null_mut()}let q=unsafe{System.realloc(p,l,n)};if !q.is_null()&&TRACK.load(Ordering::Relaxed){LIVE.fetch_sub(l.size(),Ordering::Relaxed);add(n)}q}
}
#[global_allocator]static ALLOC:Meter=Meter;
type Point=(f64,f64);type Contour=Vec<Point>;
// @SOURCE@
fn compare(picture:&Picture, contours:&[Contour]) {
    for even_odd in [false,true] {
        let a=picture.coverage(contours,even_odd).unwrap();
        let b=picture.coverage_sweep(contours,even_odd).unwrap();
        assert_eq!((a.left,a.top,a.width,a.height),(b.left,b.top,b.width,b.height));
        assert_eq!(matches!(&a.coverage,MaskCoverage::Rectangle(_)),matches!(&b.coverage,MaskCoverage::Rectangle(_)));
        for y in 0..a.height {for x in 0..a.width {assert_eq!(a.at_local(x,y).to_bits(),b.at_local(x,y).to_bits(),"{contours:?} {even_odd} {x} {y}");}}
    }
}
fn rect(x:f64,y:f64,w:f64,h:f64)->Contour{vec![(x,y),(x+w,y),(x+w,y+h),(x,y+h)]}
fn peak(f:impl FnOnce()->Mask)->usize {LIVE.store(0,Ordering::Relaxed);PEAK.store(0,Ordering::Relaxed);TRACK.store(true,Ordering::Relaxed);let mask=f();drop(mask);TRACK.store(false,Ordering::Relaxed);assert_eq!(LIVE.load(Ordering::Relaxed),0);PEAK.load(Ordering::Relaxed)}
fn main(){
 let pic=Picture{width:37,height:31,pixels:Vec::new()};
 let square=rect(1.25,2.5,20.0,12.0);assert!(matches!(pic.coverage_sweep(&[square.clone()],false).unwrap().coverage,MaskCoverage::Rectangle(_)));compare(&pic,&[square.clone()]);
 let fixtures=vec![vec![vec![(0.,0.),(20.,20.),(20.,0.),(0.,20.)]],vec![square.clone(),square.clone()],vec![square.clone(),square.iter().copied().rev().collect()],vec![vec![(0.,-0.),(-0.,20.),(0.,30.),(25.,0.)]],vec![vec![(f64::NAN,0.),(10.,10.),(f64::INFINITY,20.),(0.,30.)]],vec![vec![(f64::MAX,-f64::MAX),(-f64::MAX,f64::MAX),(5.,5.)]],vec![vec![(f64::NEG_INFINITY,0.),(10.,f64::INFINITY),(30.,-1.),(0.,30.)]],vec![vec![]],vec![vec![(1.,1.)]]];
 for shape in fixtures {compare(&pic,&shape);}
 let nan=f64::from_bits(0xfff8_0000_0000_1234);compare(&pic,&[vec![(nan,1.),(4.,12.),(-0.,-0.),(0.,20.),(f64::INFINITY,20.)]]);
 let mut ties=Vec::new();for i in 0..200{let y=(i%8)as f64*0.25;let mut shape=rect(5.,y,10.,27.-y);if i%3==0{shape.reverse();}ties.push(shape);}compare(&pic,&ties);
 let mut seed=0x5C2F_11A1u32;let mut sample=||{seed^=seed<<13;seed^=seed>>17;seed^=seed<<5;f64::from(seed%20001)/256.0-20.0};
 for phase in 0..1500 {let mut contours=Vec::new();for k in 0..(1+phase%4){let mut shape=Vec::new();for _ in 0..(3+(phase+k)%8){shape.push((sample(),sample()));}if (phase+k)%5==0{shape.push(shape[0]);}if (phase+k)%7==0{shape.reverse();}contours.push(shape);}compare(&pic,&contours);}
 let tall=Picture{width:24,height:100,pixels:Vec::new()};
 for _ in 0..400 {let y=sample()+30.;let h=sample().abs()+1.;let shape=vec![vec![(0.,y),(20.,y+0.125),(17.,y+h),(1.,y+h-0.125)]];compare(&tall,&shape);}
 let boundaries=[vec![(0.,0.125),(20.,31.875),(17.,32.125),(1.,64.125)],vec![(1.,31.875),(20.,32.125),(19.,64.125),(0.,63.875)]];compare(&tall,&boundaries);
 let failure_shape=[vec![(0.,0.),(18.,2.),(7.,20.)]];for i in 1..=4{FAIL.store(i,Ordering::Relaxed);let result=pic.coverage_sweep(&failure_shape,false);FAIL.store(0,Ordering::Relaxed);assert!(matches!(result,Err(PageRasterError::Capacity)));}compare(&pic,&failure_shape);
 let small=Picture{width:4,height:4,pixels:Vec::new()};let aligned=[rect(0.,0.,2.,2.),rect(2.,0.,2.,2.)];compare(&small,&aligned);let mask=small.coverage_sweep(&aligned,false).unwrap();let mut bits=String::new();for y in 0..4{for x in 0..4{bits.push(if mask.at(x,y)==1.0 {'1'} else {'0'});}}assert_eq!(bits,"1111111100000000");println!("aligned={bits}");
 let large=Picture{width:512,height:512,pixels:Vec::new()};let many=(0..120).map(|i|{let x=(i%64)as f64*8.0+0.25;rect(x,0.125,7.0,511.75)}).collect::<Vec<_>>();compare(&large,&many);
 let old=peak(||large.coverage(&many,false).unwrap());let new=peak(||large.coverage_sweep(&many,false).unwrap());assert!(new<old);println!("1500 random, equal-crossing, signed-zero, nonfinite/extreme, crop, rectangle and both fill rules exact");println!("peak_tracked_old={old} peak_tracked_sweep={new}");
 let mut times_old=Vec::new();let mut times_new=Vec::new();
 for round in 0..11 {if round%2==0{let t=std::time::Instant::now();std::hint::black_box(large.coverage(&many,false).unwrap());times_old.push(t.elapsed().as_nanos());let t=std::time::Instant::now();std::hint::black_box(large.coverage_sweep(&many,false).unwrap());times_new.push(t.elapsed().as_nanos());}else{let t=std::time::Instant::now();std::hint::black_box(large.coverage_sweep(&many,false).unwrap());times_new.push(t.elapsed().as_nanos());let t=std::time::Instant::now();std::hint::black_box(large.coverage(&many,false).unwrap());times_old.push(t.elapsed().as_nanos());}}
 times_old.sort_unstable();times_new.sort_unstable();println!("alternating_11_median_ns_old={} sweep={}",times_old[5],times_new[5]);
 let triangle=[vec![(0.,0.),(30.,5.),(15.,29.)]];let mut tiny_old=Vec::new();let mut tiny_new=Vec::new();
 for round in 0..7 {if round%2==0{let t=std::time::Instant::now();for _ in 0..500{std::hint::black_box(pic.coverage(&triangle,false).unwrap());}tiny_old.push(t.elapsed().as_nanos());let t=std::time::Instant::now();for _ in 0..500{std::hint::black_box(pic.coverage_sweep(&triangle,false).unwrap());}tiny_new.push(t.elapsed().as_nanos());}else{let t=std::time::Instant::now();for _ in 0..500{std::hint::black_box(pic.coverage_sweep(&triangle,false).unwrap());}tiny_new.push(t.elapsed().as_nanos());let t=std::time::Instant::now();for _ in 0..500{std::hint::black_box(pic.coverage(&triangle,false).unwrap());}tiny_old.push(t.elapsed().as_nanos());}}
 tiny_old.sort_unstable();tiny_new.sort_unstable();println!("triangle_500_alternating_7_median_ns_old={} sweep={}",tiny_old[3],tiny_new[3]);
}

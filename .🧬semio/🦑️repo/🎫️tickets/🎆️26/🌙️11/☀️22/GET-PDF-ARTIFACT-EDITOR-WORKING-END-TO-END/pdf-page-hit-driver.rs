use std::ops::Range;
use std::hint::black_box;
const PAGE_GAP:f64=16.0;
#[derive(Clone)] struct PdfPage {media_box:[f64;4],crop_box:Option<[f64;4]>,rotate:i32,user_unit:Option<f64>}
struct PdfSnapshot {pages:Vec<PdfPage>}
__VIEWPORT__
impl PageViewport{
__VIEWPORT_NEW__
__VIEWPORT_AT__
__VIEWPORT_CLIP__
__VIEWPORT_CONTAINS__
}
__VISIBLE_BOX__
#[derive(Clone,Copy,Debug)] struct PageLayout{spread:bool,cover:bool}
__ROW_OF__
__PAGE_RECTS__
__UNPLACED__
__SHEET__
impl PageSheet{
__ARRANGED__
__BASELINE__
__INDEXED__
}
struct Rand(u64);
impl Rand{fn n(&mut self)->u64{self.0^=self.0<<13;self.0^=self.0>>7;self.0^=self.0<<17;self.0}fn f(&mut self,scale:f64)->f64{(self.n()%2_000_001) as f64/1_000_000.0*scale-scale}}
fn page(w:f64,h:f64,rotate:i32)->PdfPage{PdfPage{media_box:[0.0,0.0,w,h],crop_box:None,rotate,user_unit:None}}
fn main(){
 let input=std::fs::read_to_string(std::env::args_os().nth(1).unwrap()).unwrap();
 let pages=input.lines().map(|line|{let v=line.split_whitespace().map(|x|x.parse::<f64>().unwrap()).collect::<Vec<_>>();page(v[0],v[1],v[2] as i32)}).collect();
 let snapshot=PdfSnapshot{pages};
 let layouts=[PageLayout{spread:false,cover:false},PageLayout{spread:false,cover:true},PageLayout{spread:true,cover:false},PageLayout{spread:true,cover:true}];
 let mut rng=Rand(0x92670a040531);let mut tested=0;
 for (layout_index,layout) in layouts.iter().copied().enumerate(){
  let sheet=PageSheet::arranged(&snapshot,layout);
  for (i,v) in sheet.viewports.iter().enumerate(){let [x,y,w,h]=v.clip_rect();println!("R {layout_index} {i} {x:?} {y:?} {w:?} {h:?}");}
  for q in 0..1200{
   let i=(rng.n() as usize)%sheet.viewports.len();let [l,t,w,h]=sheet.viewports[i].clip_rect();
   let(x,y)=match q%6{0=>(l,t),1=>(l+w,t+h),2=>(l+w/2.0,t+h/2.0),3=>(l+w+0.001,t+h/2.0),4=>(l+w/2.0,t+h+8.0),_=>(rng.f(1000.0),rng.f(100000.0))};
   let linear=sheet.page_at(x,y);let fast=sheet.page_at_indexed(x,y);assert_eq!(linear,fast,"fixture layout={layout_index} q={q}");
   println!("Q {layout_index} {x:?} {y:?} {}",fast.map_or(-1,|i|i as i64));tested+=1;
  }
 }
 for _ in 0..80{
  let n=(rng.n()%180)as usize;let mut pages=Vec::new();
  for _ in 0..n{pages.push(page(rng.f(1500.0).abs(),rng.f(1500.0).abs(),[0,90,180,270][(rng.n()%4)as usize]));}
  let source=PdfSnapshot{pages};
  for layout in layouts{let sheet=PageSheet::arranged(&source,layout);
   for _ in 0..100{let x=rng.f(3000.0);let y=rng.f(100000.0);assert_eq!(sheet.page_at(x,y),sheet.page_at_indexed(x,y));tested+=1;}
  }
 }
 for layout in layouts{for pages in [
  vec![page(100.0,1e308,0),page(100.0,1.0,0),page(100.0,1e308,0),page(100.0,1.0,0)],
  vec![page(100.0,f64::INFINITY,0),page(100.0,1.0,0),page(100.0,1.0,0)],
  vec![page(0.0,0.0,0),page(0.0,1.0,0),page(10.0,10.0,0)],
 ]{let sheet=PageSheet::arranged(&PdfSnapshot{pages},layout);
  for x in [f64::NEG_INFINITY,-1.0,0.0,1.0,50.0,100.0,f64::INFINITY,f64::NAN]{for y in [f64::NEG_INFINITY,-1.0,0.0,1.0,1e308,f64::INFINITY,f64::NAN]{
   assert_eq!(sheet.page_at(x,y),sheet.page_at_indexed(x,y),"edge x={x:?} y={y:?}");tested+=1;
  }}
 }}
 let edge=std::fs::read_to_string(std::env::args_os().nth(2).unwrap()).unwrap();let mut lines=edge.lines();let point=lines.next().unwrap().split_whitespace().map(|x|x.parse::<f64>().unwrap()).collect::<Vec<_>>();
 let pages=lines.map(|line|{let v=line.split_whitespace().map(|x|x.parse::<f64>().unwrap()).collect::<Vec<_>>();page(v[0],v[1],0)}).collect();
 let overlap=PageSheet::arranged(&PdfSnapshot{pages},layouts[0]);let(x,y,expected)=(point[0],point[1],point[2] as usize);
 let last=overlap.viewports.partition_point(|v|v.top<=y).checked_sub(1).filter(|&i|overlap.viewports[i].contains(x,y));
 assert_eq!(overlap.page_at(x,y),Some(expected));assert_eq!(overlap.page_at_indexed(x,y),Some(expected));assert_ne!(last,Some(expected));
 let large=PdfSnapshot{pages:(0..20_000).map(|i|page(400.0+(i%17)as f64*7.0,500.0+(i%13)as f64*9.0,0)).collect()};
 let sheet=PageSheet::arranged(&large,layouts[0]);
 fn timed(sheet:&PageSheet,fast:bool,n:usize)->(u128,usize){let now=std::time::Instant::now();let mut check=0;for i in 0..n{let index=15_000+i%5000;let v=sheet.viewports[index];let y=v.top+1.0;let out=if fast{sheet.page_at_indexed(black_box(1.0),black_box(y))}else{sheet.page_at(black_box(1.0),black_box(y))};check^=black_box(out.unwrap())}(now.elapsed().as_nanos(),black_box(check))}
 let _=timed(&sheet,false,100);let _=timed(&sheet,true,100);let mut linear=Vec::new();let mut indexed=Vec::new();for i in 0..5{let(a,b)=if i%2==0{(timed(&sheet,false,4000),timed(&sheet,true,4000))}else{let b=timed(&sheet,true,4000);let a=timed(&sheet,false,4000);(a,b)};assert_eq!(a.1,b.1);linear.push(a.0);indexed.push(b.0)}
 eprintln!("cases={tested} pages=20000 iterations=4000 linear_ns={linear:?} indexed_ns={indexed:?}");
}

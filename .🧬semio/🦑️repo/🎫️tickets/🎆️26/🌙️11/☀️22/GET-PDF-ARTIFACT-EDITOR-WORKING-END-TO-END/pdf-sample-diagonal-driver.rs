extern crate self as semio_framework_pixels;
pub struct RasterImage{pub width:u32,pub height:u32,pub pixels:Vec<u8>}
type Point=(f64,f64);
__ACTUAL_APPLY__
__ACTUAL_SAMPLE__
__CANDIDATE__
use std::hint::black_box;
#[derive(Clone,Copy)] struct Params{m:[f64;6],x:usize,y:usize,sx:f64,sy:f64,left:f64,top:f64,size:[f64;2],opacity:f64}
fn run(image:&RasterImage,p:Params,fast:bool)->Option<[f64;4]>{
 let source=|dx,dy|Some(apply(p.m,(p.x as f64+dx)/p.sx+p.left,(p.y as f64+dy)/p.sy+p.top));
 if fast{sample_image_diagonal(image,p.size,p.opacity,p.m[1]==0.0&&p.m[2]==0.0,source)}else{sample_image(image,p.size,p.opacity,source)}
}
fn bits(v:Option<[f64;4]>)->Option<[u64;4]>{v.map(|a|a.map(f64::to_bits))}
struct Rand(u64);
impl Rand{fn n(&mut self)->u64{self.0^=self.0<<13;self.0^=self.0>>7;self.0^=self.0<<17;self.0}fn f(&mut self,scale:f64)->f64{(self.n()%2_000_001) as f64/1_000_000.0*scale-scale}}
fn main(){
 let file=std::env::args_os().nth(1).unwrap();let pixels=std::fs::read(file).unwrap();assert_eq!(pixels.len(),37*33*4);
 let image=RasterImage{width:37,height:33,pixels};
 let mut rng=Rand(0x20b24c13af1234);let mut checked=0;
 for image in [&image,&RasterImage{width:1,height:1,pixels:vec![0,0,0,0]},&RasterImage{width:2,height:2,pixels:vec![17,68,170,255,42,88,21,0,63,38,77,128,255,33,90,255]},&RasterImage{width:2,height:2,pixels:vec![1,2,3]}]{
  for i in 0..50_000{
   let diag=i%4!=0;let a=rng.f(9.0);let d=rng.f(9.0);let o=if rng.n()&1==0{0.0}else{-0.0};
   let m=[a,if diag{o}else{rng.f(2.0)},if diag{-o}else{rng.f(2.0)},d,rng.f(100.0),rng.f(100.0)];
   let p=Params{m,x:(rng.n()%100) as usize,y:(rng.n()%100) as usize,sx:rng.f(4.0).abs()+0.01,sy:rng.f(4.0).abs()+0.01,left:rng.f(100.0),top:rng.f(100.0),size:[rng.f(100.0).abs()+0.01,rng.f(100.0).abs()+0.01],opacity:rng.f(2.0)};
   let original=bits(run(image,p,false));let optimized=bits(run(image,p,true));assert_eq!(original,optimized,"random {i} dimensions={}x{}",image.width,image.height);checked+=1;
  }
 }
 for a in [0.0,-0.0,1.0,-1.0,1e308,-1e308]{for d in [0.0,-0.0,1.0,-1.0,1e308,-1e308]{for scale in [1e-320,1e-300,1.0,1e300]{for size in [0.0,-0.0,1e-320,1.0,f64::INFINITY]{
  let p=Params{m:[a,-0.0,0.0,d,-0.0,0.0],x:1,y:1,sx:scale,sy:scale,left:-1.0,top:1.0,size:[size,size],opacity:1.0};
  assert_eq!(bits(run(&image,p,false)),bits(run(&image,p,true)),"extreme {a} {d} {scale}");checked+=1;
 }}}}
 let p=Params{m:[0.73,0.0,0.0,0.91,2.0,3.0],x:1,y:2,sx:1.0,sy:1.0,left:0.0,top:0.0,size:[37.0,33.0],opacity:0.83};
 for (x,y) in [(0,0),(1,2),(36,32),(100,100)]{let mut q=p;q.x=x;q.y=y;println!("oracle={:?}",bits(run(&image,q,true)));}
 fn timed(image:&RasterImage,p:Params,fast:bool,n:usize)->(u128,u64){
  let now=std::time::Instant::now();let mut check=0;
  for i in 0..n{let mut p=p;p.x=i%37;p.y=(i/37)%33;let v=black_box(run(black_box(image),black_box(p),fast));check^=v.map_or(0,|v|v[0].to_bits());}
  (now.elapsed().as_nanos(),black_box(check))
 }
 let _=timed(&image,p,false,1000);let _=timed(&image,p,true,1000);
 let mut base=Vec::new();let mut fast=Vec::new();for i in 0..5{
  let(a,b)=if i%2==0{(timed(&image,p,false,150_000),timed(&image,p,true,150_000))}else{let b=timed(&image,p,true,150_000);let a=timed(&image,p,false,150_000);(a,b)};
  assert_eq!(a.1,b.1);base.push(a.0);fast.push(b.0);
 }
 println!("cases={checked} baseline_ns={base:?} diagonal_ns={fast:?} iterations_per_trial=150000");
}

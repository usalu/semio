extern crate self as semio_framework_2d_engine;
extern crate self as semio_framework_value;
extern crate self as semio_framework_value_persistent;
pub type Vec2=[f64;2];
#[macro_export] macro_rules! artifact_retire_leaf { ($t:ty)=>{} }
pub mod list { pub struct PagedList<T,const N:usize>(pub Vec<T>); impl<T,const N:usize> PagedList<T,N>{pub fn get(&self,n:usize)->Option<&T>{self.0.get(n)}} }
#[path="/Users/ueli/Documents/semio/✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📤️export/🎨️faithful-primitives/📐️affine/🦀️.rs"] mod affine;
use affine::*;
struct Edges(Vec<AffineEdge>);
impl AffineEdges for Edges { fn edge(&self,n:usize)->Option<AffineEdge>{self.0.get(n).copied()} }
fn main(){let mut seed=17u64; let mut visits=[0usize;2]; let start=std::time::Instant::now(); for _ in 0..10000 {seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1); let f=|v:u64| (v%1000) as f64/31.0-10.0; let x=f(seed);let y=f(seed>>11);let w=f(seed>>22).abs()+0.01;let h=f(seed>>33).abs()+0.01;let edges=Edges(vec![AffineEdge{a:[x,y],b:[x+w,y],stroke:true},AffineEdge{a:[x+w,y],b:[x+w,y+h],stroke:true},AffineEdge{a:[x+w,y+h],b:[x,y+h],stroke:true},AffineEdge{a:[x,y+h],b:[x,y],stroke:true}]);let m=[1.2,0.0,0.3,0.8,2.0,-1.0];let inv=inverse_linear(m).unwrap();let px=(seed%40)as u32;let py=((seed>>8)%40)as u32; let mut values=[[0.0;2];2]; for j in 0..2 {let mut cursor=AffineCoverageCursor::default(); loop {let t=cursor.advance(&edges,m,Some(inv),if j==0{None}else{Some(0.0)},px,py,1); visits[j]+=t.visited;if let Some(c)=t.coverage{values[j]=c;break}}} assert_eq!(values[0],values[1]);} println!("10000 cases passed; grouped visits {} reference visits {}; elapsed {:?}",visits[0],visits[1],start.elapsed());}

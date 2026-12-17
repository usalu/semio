import assert from "node:assert/strict";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🔨️modules/📐️slot-boundaries/",lib=root+"🦀️.rs",path=root+"🪵️dowel-pair/🦀️.rs",before=globalThis.dowelJigPrefix?.get(lib)??await Bun.file(lib).text();assert(!await Bun.file(path).exists());
const body=`//! 🪵️ Closed paired blind sockets and a separate ideal dowel envelope.
use semio_framework_3d_brep_engine::{Brep,BrepError,GeometryHandle};
/// 🪪️ A native-validated socket with the exact output handle and signed world axis.
#[derive(Clone,Debug)]
pub struct SocketCertificate { output:GeometryHandle, entry:[f64;3], axis:[f64;3], depth:f64, web:f64 }
impl SocketCertificate {
    /// 🔐️ Ensures the evidence accompanies the output it certified.
    pub fn matches(&self,handle:&GeometryHandle)->bool{self.output.as_str()==handle.as_str()}
    /// 📍️ The assembled entry and signed inward axis.
    pub fn placement(&self)->([f64;3],[f64;3]){(self.entry,self.axis)}
    /// 📏️ Blind depth and retained web.
    pub fn dimensions(&self)->(f64,f64){(self.depth,self.web)}
}
/// 📦️ Two independently closed socketed members and an ideal separate dowel.
pub struct DowelPair {pub first:GeometryHandle,pub second:GeometryHandle,pub dowel:GeometryHandle,pub sockets:[SocketCertificate;2]}
/// 🪵️ Executes only after the caller certifies both timber members and witnessed alignment.
pub fn exact_pair(kernel:&mut Brep,first:&GeometryHandle,second:&GeometryHandle,entry_a:[f64;3],entry_b:[f64;3],offset:[f64;3],radius:f64,depth:f64,pin_length:f64,minimum_web:f64)->Result<DowelPair,BrepError>{
 let invalid=||BrepError::InvalidInput("paired sockets require matched opposed faces, depth and retained webs".into());
 if first.as_str()==second.as_str(){return Err(invalid())}
 if !entry_a.into_iter().chain(entry_b).chain(offset).chain([radius,depth,pin_length,minimum_web]).all(f64::is_finite)||radius<=0.0||minimum_web<=0.0||pin_length<=0.0||depth<=pin_length/2.0{return Err(invalid())}
 let a=kernel.bounds_sync(first)?;let b=kernel.bounds_sync(second)?;
 let near=|x:f64,y:f64|(x-y).abs()<=Brep::annular_drill_tolerance();
 if !near(entry_a[0],a.max[0])||!near(entry_b[0],b.min[0])||!near(entry_a[0],entry_b[0]+offset[0])||!(1..3).all(|i|near(entry_a[i],entry_b[i]+offset[i])){return Err(invalid())}
 let webs=[a.max[0]-a.min[0]-depth,b.max[0]-b.min[0]-depth];if webs.into_iter().any(|w|!w.is_finite()||w<minimum_web){return Err(invalid())}
 let mut owned=Vec::new();let result=(||{
  let first_out=kernel.flat_x_bore_sync(first,entry_a,radius,depth,true)?;owned.push(first_out.clone());
  let raw_second=kernel.flat_x_bore_sync(second,entry_b,radius,depth,false)?;owned.push(raw_second.clone());
  let expected=std::f64::consts::PI*radius*radius*depth;let tolerance=1e-12_f64.max(expected*1e-5);
  for (input,output) in [(first,&first_out),(second,&raw_second)]{let removed=kernel.precise_volume_sync(input)?-kernel.precise_volume_sync(output)?;if !removed.is_finite()||(removed-expected).abs()>tolerance{return Err(BrepError::Operation(format!("socket volume differs: {removed:.17e} vs {expected:.17e}")))}}
  let second_out=kernel.translate_sync(&raw_second,offset)?;owned.push(second_out.clone());
  let pin=kernel.cylinder_prim_sync(radius,pin_length)?;owned.push(pin.clone());
  let pin=kernel.rotate_sync(&pin,[0.0,1.0,0.0],std::f64::consts::FRAC_PI_2)?;owned.push(pin.clone());
  let dowel=kernel.translate_sync(&pin,[entry_a[0]-pin_length/2.0,entry_a[1],entry_a[2]])?;owned.push(dowel.clone());
  for shape in [&first_out,&second_out,&dowel]{kernel.validate_gate_sync(shape).map_err(|error|BrepError::Operation(format!("paired socket boundary failed validation: {error:?}")))?;}
  let second_entry=std::array::from_fn(|i|entry_b[i]+offset[i]);
  Ok(DowelPair {sockets:[SocketCertificate{output:first_out.clone(),entry:entry_a,axis:[-1.0,0.0,0.0],depth,web:webs[0]},SocketCertificate{output:second_out.clone(),entry:second_entry,axis:[1.0,0.0,0.0],depth,web:webs[1]}],first:first_out,second:second_out,dowel})
 })();
 match result {Ok(pair)=>{for handle in owned {if ![&pair.first,&pair.second,&pair.dowel].into_iter().any(|keep|keep.as_str()==handle.as_str()){kernel.dispose_sync(&handle)}}Ok(pair)},Err(error)=>{for handle in owned.into_iter().rev(){kernel.dispose_sync(&handle)}Err(error)}}
}
`;
const after=before+'\n#[path = "🪵️dowel-pair/🦀️.rs"]\npub mod dowel_pair;\n';
for(const [p,s]of [[lib,after],[path,body]]){let r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(s),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,p+" "+r.stderr.toString())}
export const plannedEdits=[[lib,before,after],[path,null,body]];console.log("Atomic certified paired flat sockets, assembly translation and separate envelope staged.");

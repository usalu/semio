//! 🧪 Ticket-local direct-write candidate; not mounted.
struct SvgPoint<'a>(&'a Value);
impl std::fmt::Display for SvgPoint<'_>{fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{write!(out,"{} {}",number(&self.0[0]),number(&self.0[1]))}}
fn path_data_direct(segments:&Value)->String{
 use std::fmt::Write;
 let mut data=String::new();
 for segment in segments.as_array().into_iter().flatten(){let to=&segment["to"];match segment["kind"].as_str().unwrap_or_default(){
  "move"=>write!(&mut data,"M{}",SvgPoint(to)).expect("writing SVG point to String"),
  "close"=>data.push('Z'),
  _ if segment["ctrl1"].is_array()&&segment["ctrl2"].is_array()=>write!(&mut data,"C{} {} {}",SvgPoint(&segment["ctrl1"]),SvgPoint(&segment["ctrl2"]),SvgPoint(to)).expect("writing SVG cubic to String"),
  _ if segment["ctrl1"].is_array()=>write!(&mut data,"Q{} {}",SvgPoint(&segment["ctrl1"]),SvgPoint(to)).expect("writing SVG quadratic to String"),
  _=>write!(&mut data,"L{}",SvgPoint(to)).expect("writing SVG line to String"),
 }}data
}

//! 🪪 Bounded private selection witness kernel; committed producer/host integration is required.
#[derive(Clone,Copy,PartialEq,Eq)] pub enum Locale { En, De }
pub struct Witness { revision:[u8;32], instance:u32, entity:u64, window:[u8;512], window_len:usize, locale:Locale, name:[u8;1020], name_len:usize, live:bool }
impl Witness {
 pub fn capture(revision:[u8;32],instance:u32,entity:u64,window:&str,locale:Locale,name:&str)->Option<Self>{
  if entity==0 || window.is_empty() || window.len()>512 || name.len()>1020{return None}
  let mut w=Self{revision,instance,entity,window:[0;512],window_len:window.len(),locale,name:[0;1020],name_len:name.len(),live:true};
  w.window[..window.len()].copy_from_slice(window.as_bytes()); w.name[..name.len()].copy_from_slice(name.as_bytes()); Some(w)
 }
 pub fn admits(&self,revision:[u8;32],instance:u32,entity:u64,window:&str,locale:Locale,name:&str,cancelled:bool)->bool{
  self.live && !cancelled && self.revision==revision && self.instance==instance && self.entity==entity && self.locale==locale && self.window[..self.window_len]==*window.as_bytes() && self.name[..self.name_len]==*name.as_bytes()
 }
 pub fn retire(&mut self){ self.live=false; }
}

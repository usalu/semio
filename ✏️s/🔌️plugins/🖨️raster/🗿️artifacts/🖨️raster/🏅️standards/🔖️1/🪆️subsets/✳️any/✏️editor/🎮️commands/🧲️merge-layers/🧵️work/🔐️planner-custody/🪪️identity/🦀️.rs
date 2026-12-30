/// 🪪️ Guards stable physical identities; authorization remains with the captured original read.
#[derive(Clone,Copy)]
pub struct SourceIdentity {command:usize,snapshot:usize,ids:usize,count:usize}
impl SourceIdentity {
 /// 🧷️ Records the original objects without retaining references.
 pub fn new<C,S>(command:&C,snapshot:&S,ids:&[String])->Self {Self{command:command as *const C as usize,snapshot:snapshot as *const S as usize,ids:ids.as_ptr() as usize,count:ids.len()}}
 /// ✅️ Tests whether the same objects still back the original turn.
 pub fn matches<C,S>(&self,command:&C,snapshot:&S,ids:&[String])->bool {self.command==command as *const C as usize&&self.snapshot==snapshot as *const S as usize&&self.ids==ids.as_ptr() as usize&&self.count==ids.len()}
}

//! 📃️ Borrowed selection receipt source; the mounted operation remains its original authority.
use semio_framework_pack_json::{JsonWriteNode,JsonWriteSource};
use semio_framework_value::{ValueError,ValueRefusalKind};
use semio_plugin_window_transient::window_transient::{CommittedWindowTextSelection,WindowTransientCommittedRead};

struct Decimal { bytes:[u8;20], start:usize }
impl Decimal {
 fn new(mut value:u64)->Self { let mut bytes=[0;20];let mut start=20;loop{start-=1;bytes[start]=b'0'+(value%10) as u8;value/=10;if value==0{break}}Self{bytes,start} }
 fn text(&self)->&str{std::str::from_utf8(&self.bytes[self.start..]).expect("decimal digits are UTF-8")}
}
/// 🪪️ A page source whose operation, window and result are borrowed from one retained accepted publication.
pub struct WindowSelectionPageSource<'a>{read:WindowTransientCommittedRead<'a>,numbers:[Decimal;10],instance:u32,selection:Option<CommittedWindowTextSelection>}
impl<'a> WindowSelectionPageSource<'a>{
 pub(super) fn byte_bound(&self)->Option<usize>{self.read.window_id().len().checked_add(self.read.window_kind_id().len())?.checked_mul(6)?.checked_add(768)}
 pub(crate) fn new(read:WindowTransientCommittedRead<'a>,origin:semio_framework::kernel::MountedUiActionOrigin,operation_generation:u64,instance:u32,selection:Option<CommittedWindowTextSelection>)->Self{
  let receipt=read.receipt();let (start,end,splice)=selection.map_or((0,0,0),|s|(s.start,s.end,s.splice));
  Self{numbers:[Decimal::new(origin.activation_generation),Decimal::new(origin.action_sequence),Decimal::new(read.operation().0),Decimal::new(operation_generation),Decimal::new(read.document_generation()),Decimal::new(receipt.generation_before),Decimal::new(receipt.generation_after),Decimal::new(start),Decimal::new(end),Decimal::new(splice)],read,instance,selection:selection.map(|_|CommittedWindowTextSelection{start,end,splice})}
 }
}
fn absent()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"window selection page path is absent")}
impl JsonWriteSource for WindowSelectionPageSource<'_>{
 fn node_at_path(&self,path:&[usize])->Result<JsonWriteNode<'_>,ValueError>{match path{
  []=>Ok(JsonWriteNode::Object(13)),[0]=>Ok(JsonWriteNode::Number(semio_framework_value::Number::UInt(1))),[1]=>Ok(JsonWriteNode::String("window-transient-text-selection")),
  [2]=>Ok(JsonWriteNode::String(self.numbers[0].text())),[3]=>Ok(JsonWriteNode::String(self.numbers[1].text())),[4]=>Ok(JsonWriteNode::String(self.numbers[2].text())),[5]=>Ok(JsonWriteNode::String(self.numbers[3].text())),[6]=>Ok(JsonWriteNode::Number(semio_framework_value::Number::UInt(self.instance as u64))),[7]=>Ok(JsonWriteNode::String(self.numbers[4].text())),[8]=>Ok(JsonWriteNode::String(self.read.window_id())),[9]=>Ok(JsonWriteNode::String(self.read.window_kind_id())),[10]=>Ok(JsonWriteNode::String(self.numbers[5].text())),[11]=>Ok(JsonWriteNode::String(self.numbers[6].text())),[12]=>Ok(if self.selection.is_some(){JsonWriteNode::Object(3)}else{JsonWriteNode::Null}),[12,0] if self.selection.is_some()=>Ok(JsonWriteNode::String(self.numbers[7].text())),[12,1] if self.selection.is_some()=>Ok(JsonWriteNode::String(self.numbers[8].text())),[12,2] if self.selection.is_some()=>Ok(JsonWriteNode::String(self.numbers[9].text())),_=>Err(absent())}}
 fn object_key_at_path(&self,path:&[usize],index:usize)->Result<&str,ValueError>{match path{[]=>["version","kind","activationGeneration","actionSequence","operationId","operationGeneration","instanceId","documentGeneration","windowId","windowKindId","generationBefore","generationAfter","selection"].get(index).copied().ok_or_else(absent),[12] if self.selection.is_some()=>["start","end","splice"].get(index).copied().ok_or_else(absent),_=>Err(absent())}}
}

#[cfg(test)]
mod tests{
 use super::*;
 #[test] fn decimal_preserves_full_u64(){for value in [0,1,7,10,u64::MAX]{assert_eq!(Decimal::new(value).text(),value.to_string());}}
}

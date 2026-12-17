use std::mem::size_of;
use semio_ui_contract as ui;
struct Flat { parent:Option<usize>, node:ui::BuiltNode, children:ui::UiNodeChildren }
fn main(){
 println!("FlatPresentedNode equivalent {}",size_of::<Flat>());
 println!("UiPatchOp {}",size_of::<ui::UiPatchOp>());
 println!("UiNodeRecord {}",size_of::<ui::UiNodeRecord>());
 println!("Component {}",size_of::<ui::Component>());
 println!("UiNodeBindings {}",size_of::<ui::UiNodeBindings>());
 println!("UiDocumentAssembly {}",size_of::<ui::UiDocumentAssembly>());
 println!("UiDocumentAssembly required_open_bytes {}",ui::UiDocumentAssembly::required_open_bytes());
 println!("UiNodeChildren {}",size_of::<ui::UiNodeChildren>());
 println!("BuiltNode {}",size_of::<ui::BuiltNode>());
 println!("RowAction {} ActionBinding {}",size_of::<ui::RowAction>(),size_of::<ui::ActionBinding>());
 let mut list=ui::UiFixedList::<u8>::default();list.try_push(0).unwrap();println!("UiFixedList<u8> len {} capacity {} allocated {}",list.len(),list.capacity(),list.allocated_bytes());
 let mut rows=ui::UiFixedList::<ui::RowAction>::default();while !rows.has_reserved_slot(){let n=rows.next_allocation_bytes().unwrap();rows.try_reserve_one(n).unwrap();}println!("RowAction list capacity {} allocated {} census_backing {}",rows.capacity(),rows.allocated_bytes(),rows.capacity()*size_of::<ui::RowAction>()*3);
 let mut acts=ui::UiFixedList::<ui::ActionBinding>::default();while !acts.has_reserved_slot(){let n=acts.next_allocation_bytes().unwrap();acts.try_reserve_one(n).unwrap();}println!("ActionBinding list capacity {} allocated {} census_backing {}",acts.capacity(),acts.allocated_bytes(),acts.capacity()*size_of::<ui::ActionBinding>()*3);
 let mut ops=ui::UiPatchOps::default();
 for n in 0..57 { ops.try_push(ui::UiPatchOp::Remove {id:ui::UiNodeId(n)}).unwrap(); if [1,55,57].contains(&(n+1)){println!("PatchOps {} allocated {}",n+1,ops.allocated_bytes());} }
}

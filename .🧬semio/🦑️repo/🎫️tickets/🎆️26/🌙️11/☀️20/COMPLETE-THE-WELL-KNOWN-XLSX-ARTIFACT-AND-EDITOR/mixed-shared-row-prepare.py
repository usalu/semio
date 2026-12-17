from pathlib import Path

ticket = Path(__file__).resolve().parent
stage = ticket / "🗑️generated"
out = stage / "store-mixed-shared-row"
out.mkdir(parents=True, exist_ok=True)
base = (stage / "store-shared-index-writer/fixture.rs").read_text()
base = base.replace('extern crate self as semio_framework_value;', 'extern crate self as semio_framework_value;extern crate self as semio_framework_value_control_contract;extern crate self as semio_framework_value_original_vector;')
base = base.replace('pub struct RetainedWorkOutcome<T>{result:Result<T,ValueError>,work:u128}', 'pub struct RetainedWorkOutcome<T=RetainedCloneStep,E=ValueError>{result:Result<T,E>,work:u128}')
base = base.replace('pub type OriginalWorkActionIdentity=u64;pub use crate::RetainedCloneClose;', 'pub type OriginalWorkActionIdentity=u64;pub use crate::{RetainedCloneClose,OriginalEffectReply};')
base = base.replace('#[derive(Clone,Copy)]pub(super) struct VacantTarget;', '#[derive(Clone,Copy)]pub(super) struct VacantTarget{pub ordinal:usize,pub row:u32,pub column:u32,pub site:crate::site::Site}')
base = base.replace('pub value:(u64,usize,usize,usize),pub action:u64}', 'pub value:(u64,usize,usize,usize),pub action:u64,pub ordinal:usize,pub column:u32}')
base = base.replace('Ok(VacantTarget)}', 'Ok(VacantTarget{ordinal:self.ordinal,row:7,column:self.column,site:crate::site::Site::MissingCell{sheet_data:1,row:0,gap:0}})}')
base = base.replace('Ok((name,7,1))', 'Ok((name,7,self.column))')
base = base.replace('action:id-1}', 'action:id-1,ordinal:0,column:1}')
base = base.replace('node("w:row", &[], vec![])', 'node("w:row", &[], vec![node("w:c", &[("r","C7")], vec![node("w:v", &[], vec![XmlNode::Text{text:"9".into()}])])])')
queue = (stage / "store-array-sparse-backlog/queue-model.rs").read_text()
queue = queue[queue.index("#[derive(Clone, Copy, Debug)]\npub struct PagedListError"):]
base += '\nuse std::mem::size_of;\n' + queue
base += (stage / "store-array-vacant-inline-backlog/support.rs").read_text()
base = base.replace('pub mod retirement {use super::*;', 'pub mod retirement {use super::*;pub use crate::RetireOwned;')
base += (out / "support.rs").read_text()
base += '\n#[path="' + str(stage / "store-array-sparse-insert/order.rs") + '"]mod order;\n'
base += '#[path="' + str(stage / "store-array-vacant-inline-backlog/backlog.rs") + '"]mod backlog;\n'
base += '#[path="' + str(stage / "store-array-sparse-backlog/cell-route.rs") + '"]mod cell_route;\n'
base += '#[path="' + str(stage / "store-array-sparse-insert/merge.rs") + '"]mod merge;\n'
base += '#[path="' + str(stage / "store-array-sparse-flush/flush.rs") + '"]mod flush;\n'
base += 'mod vacant_writer{pub(super) use crate::writer::StoreVacantNumeric;}\n'
native = Path("🧰️framework/🔨️modules/🌱️value/♻️retirement/📋️original-vector/🦀️.rs").read_text()
methods = ("constructor_demand", "admit_into", "remaining", "next_take_demand", "take_front_into")
base += '\nimpl<T:RetireOwned> OriginalVectorCursor<T>{\n' + '\n'.join(next(line for line in native.splitlines() if f" pub fn {name}" in line) for name in methods) + '\n}\n'
allocation = Path("🧰️framework/🔨️modules/🌱️value/🛬️decode/🏭️construction/📦️backing/🦀️.rs").read_text()
start = allocation.index("pub fn allocate_empty_vec")
end = allocation.index("\n}", start) + 2
base += "\npub mod native_decoding{use super::*;fn invalid(s:&'static str)->ValueError{ValueError::invariant(s)}\n" + allocation[start:end] + "\n}\n"
copy = (stage / "store-array-forward-copy/copy.rs").read_text()
start = copy.index("    pub(super) fn worksheet(")
end = copy.index("    /// 📬 Transfers", start)
base += '''
mod array_forward_copy { use super::*;use crate::retained_clone::OriginalWorkActionIdentity;type Node<'a>=Ref<'a,XmlNode>;
 #[derive(Clone,Copy)] struct Binding{original:(u64,usize,usize,usize)}
 pub(super) struct ForwardWorksheetCopy{closing:bool,frozen:Option<OriginalWorkActionIdentity>,active:Option<()>,value:Option<XmlNode>,binding:Option<Binding>}
 fn invalid()->ValueError{ValueError::invariant("copy")}
 impl ForwardWorksheetCopy {fn authenticate(&self,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{if effect.issuer==7{Ok(())}else{Err(invalid())}}
''' + copy[start:end] + "}\n}\n"
base += (out / "law.rs").read_text()
assert 'pub ordinal:usize,pub column:u32' in base and 'Result<VacantTarget,ValueError>' in base
(out / "fixture.rs").write_text(base)

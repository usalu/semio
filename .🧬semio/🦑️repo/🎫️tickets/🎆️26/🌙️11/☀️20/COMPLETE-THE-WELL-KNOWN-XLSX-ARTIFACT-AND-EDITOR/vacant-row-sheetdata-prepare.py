from pathlib import Path

ticket = Path(__file__).resolve().parent
stage = ticket / "🗑️generated"
out = stage / "store-array-vacant-row-sheetdata"
out.mkdir(parents=True, exist_ok=True)
base = (stage / "store-array-vacant-missing-row/fixture.rs").read_text()
base = base.replace("issuer:u64,work:u64,fuel:u64", "issuer:u64,action:u64,work:u64,fuel:u64")
base = base.replace("RetainedAllocationEffect{issuer:self.issuer,work:0", "RetainedAllocationEffect{issuer:self.issuer,action:self.action,work:0")
base = base.replace("RetainedAllocationEffect{issuer:7,work:0", "RetainedAllocationEffect{issuer:7,action:0,work:0")
base = base.replace("impl Turn{fn issuer(self)->u64{self.0}}", "impl Turn{fn issuer(self)->u64{self.0}fn action_identity(self)->u64{self.0}}")
base = base.replace("impl RetainedAllocationEffect<'_>{fn grant", "impl RetainedAllocationEffect<'_>{fn work_identity(&self)->Turn{Turn(self.action)}fn grant")
base = base.replace("pub type OriginalSourceTurnIssuerIdentity=u64;", "pub type OriginalSourceTurnIssuerIdentity=u64;pub type OriginalWorkActionIdentity=u64;pub use crate::RetainedCloneClose;")
base = base.replace("mod retirement{", "mod retirement{pub use crate::RetireOwned;")
start = base.index("impl OriginalVectorCursor<XmlNode>{")
end = base.index("\nfn heap(v:&XmlNode)", start)
cursor = base[start:end].replace("impl OriginalVectorCursor<XmlNode>{", "impl<T:RetireOwned> OriginalVectorCursor<T>{").replace("<XmlNode>", "<T>").replace("heap(v)", "v.heap()")
cursor = cursor[:-2] + '''
 fn remaining(&self)->&[T]{self.items.as_deref().unwrap_or(&[])}
 fn next_take_demand(&self)->RetirementDemand{RetirementDemand{copy_bytes:std::mem::size_of::<Option<T>>()+std::mem::size_of::<Option<Vec<T>>>(),depth:1,..Default::default()}}
 fn take_front_into<'r>(&mut self,output:&mut Option<T>,effect:&mut RetainedAllocationEffect<'_>,reply:retained_clone::OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{let d=self.next_take_demand();if !retained_clone::retained_clone_grant_admits(effect.grant(),d)||!effect.performed(1)?{return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}*output=Some(self.items.as_mut().unwrap().remove(0));Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))))}
 fn fixture_close(&mut self)->(usize,Vec<T>){let values=self.items.take().unwrap();(values.capacity()*std::mem::size_of::<T>(),values)}
}
'''
base = base[:start] + cursor + base[end:]
base = base.replace('let parent=XmlNode::Element{name:"s:sheetData".into(),attrs:vec![],children:vec![]};', 'let parent=XmlNode::Element{name:"s:sheetData".into(),attrs:vec![],children:vec![element("s:row",&[("r","8")],vec![element("s:c",&[("r","F8")],vec![element("s:v",&[],vec![XmlNode::Text{text:"9".into()}])])])]};')
base = base.replace('released+=retire_row(row);assert_eq!(allocated,released+heap(node));', 'released+=retire_row(row);assert_eq!(allocated,released+heap(node));flush_row(parent,&mut output);')
queue = (stage / "store-array-sparse-backlog/queue-model.rs").read_text()
queue = queue[queue.index("#[derive(Clone, Copy, Debug)]\npub struct PagedListError"):]
base += "\nuse std::mem::size_of;\n" + queue
base += (out / "support.rs").read_text()
base += '\n#[path="' + str(stage / "store-array-sparse-insert/order.rs") + '"]mod order;\n'
base += '#[path="' + str(stage / "store-array-vacant-inline-backlog/backlog.rs") + '"]mod backlog;\n'
base += '#[path="' + str(stage / "store-array-sparse-insert/merge.rs") + '"]mod merge;\n'
base += '#[path="' + str(stage / "store-array-sparse-flush/flush.rs") + '"]mod flush;\n'
allocation = Path("🧰️framework/🔨️modules/🌱️value/🛬️decode/🏭️construction/📦️backing/🦀️.rs").read_text()
start = allocation.index("pub fn allocate_empty_vec")
end = allocation.index("\n}", start) + 2
base += "\npub mod native_decoding{use super::*;fn invalid(s:&'static str)->ValueError{ValueError::invariant(s)}\n" + allocation[start:end] + "\n}\n"
copy = (stage / "store-array-forward-copy/copy.rs").read_text()
start = copy.index("    pub(super) fn worksheet(")
end = copy.index("    /// 📬 Transfers", start)
base += '''
mod array_forward_copy { use super::*;type Node<'a>=RetainedCloneRef<'a,XmlNode>;
 #[derive(Clone,Copy)] struct Binding{original:(u64,usize,usize,usize)}
 pub(super) struct ForwardWorksheetCopy{closing:bool,frozen:bool,active:Option<()>,value:Option<XmlNode>,binding:Option<Binding>}
 fn invalid()->ValueError{ValueError::invariant("copy")}
 impl ForwardWorksheetCopy {fn authenticate(&self,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{if effect.issuer==7{Ok(())}else{Err(invalid())}}
''' + copy[start:end] + "}\n}\n"
base += (out / "law.rs").read_text()
(out / "fixture.rs").write_text(base)

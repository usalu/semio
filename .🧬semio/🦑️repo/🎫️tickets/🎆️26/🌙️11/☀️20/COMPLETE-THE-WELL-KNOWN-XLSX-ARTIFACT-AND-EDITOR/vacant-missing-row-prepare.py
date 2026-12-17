from pathlib import Path

ticket = Path(__file__).resolve().parent
stage = ticket / "🗑️generated"
out = stage / "store-array-vacant-missing-row"
out.mkdir(parents=True, exist_ok=True)
base = (stage / "store-array-vacant-inline-cell/run/fixture.rs").read_text().split("use retained_clone::RetainedCloneRef;use author::", 1)[0]
reply = """pub struct OriginalEffectReply<'a,T,E>{pub slot:&'a mut Option<Result<T,E>>}pub struct OriginalEffectReplyComplete<'a,T,E>(pub std::marker::PhantomData<&'a (T,E)>);impl<'a,T,E> OriginalEffectReply<'a,T,E>{pub fn borrow(slot:&'a mut Option<Result<T,E>>)->Result<Self,crate::ValueError>{Ok(Self{slot})}pub fn complete(self,value:Result<T,E>)->OriginalEffectReplyComplete<'a,T,E>{*self.slot=Some(value);OriginalEffectReplyComplete(Default::default())}pub fn pending(self)->OriginalEffectReplyComplete<'a,T,E>{OriginalEffectReplyComplete(Default::default())}}
"""
base = base.replace("pub mod retained_clone{", "pub mod retained_clone{\n" + reply, 1)
base += '\n#[path="' + str(stage / "store-array-vacant-inline-plain/inline.rs") + '"] mod inline;\n'
base += (stage / "store-array-vacant-row/model-extra.rs").read_text()
base += '\n#[path="' + str(stage / "store-array-vacant-row/row.rs") + '"] mod row;\n'
base += (out / "law.rs").read_text()
(out / "fixture.rs").write_text(base)

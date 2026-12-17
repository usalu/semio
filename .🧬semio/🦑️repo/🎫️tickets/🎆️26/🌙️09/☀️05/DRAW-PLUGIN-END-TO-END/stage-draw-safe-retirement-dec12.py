"""🧪 Try safe fieldwise retirement on the exact coordinator constructor stage."""
from pathlib import Path
import hashlib
p=Path(__file__).resolve().parent
base=p/'🗑️generated/draw-scene-safe-constructor-dec12.rs'
prototype=p/'draw-vector-fieldwise-retirement-dec12.rs'
assert hashlib.sha256(base.read_bytes()).hexdigest()=='840649d5f2f9c1b8f7acdc9e1a2098712dfc54bac1f757e757d7fdfb69d3811c'
assert hashlib.sha256(prototype.read_bytes()).hexdigest()=='4f8c28db4faf2ff7e50c5618d9ac6cd1dba7f8b93aabc7856ee4d6d743415ef3'
s=base.read_text();q=prototype.read_text()
i=s.index(' pub fn into_retirement(mut self)->(DocumentVectorRetirement');j=s.index(' pub fn cancel(&mut self)',i)
new=""" pub fn into_retirement(mut self)->(DocumentVectorRetirement<'a>,Option<DocumentScenePlan>){
  let output=if self.progress.done&&!self.cancelled&&self.failure.is_none(){self.output.take()}else{None};
  let source=self.source.take();let children=Some(std::mem::take(&mut self.retired_children));let plans=Some(std::mem::take(&mut self.retired_plans));
  (DocumentVectorRetirement{source,job:self,children,plans,close:semio_framework_value::retained_clone::RetainedCloneClose::default()},output)
 }
"""
s=s[:i]+new+s[j:]
i=s.index('#[derive(semio_framework_value::RetireOwned)]\n#[value(send_only)]\nstruct DocumentVectorOwners');j=s.index('#[derive(semio_framework_value::RetireOwned)]\n#[value(send_only)]\n#[doc(hidden)]\npub struct BorrowedVectorOwners',i)
a=q.index('/// 🔐️ Actual private byte ownership closes');b=q.index('#[derive(semio_framework_value::RetireOwned)]\n#[value(send_only)]\n#[doc(hidden)]\npub struct BorrowedVectorOwners',a)
replacement=q[a:b].replace("job:std::mem::ManuallyDrop<DocumentVectorJob<'a>>","job:DocumentVectorJob<'a>")
old="""impl Drop for DocumentVectorRetirement<'_>{fn drop(&mut self){let empty=self.terminal_is_empty();assert!(std::thread::panicking()||empty,"vector retirement requires funded closure");if empty{unsafe{std::mem::ManuallyDrop::drop(&mut self.job)}}}}"""
new="""impl Drop for DocumentVectorRetirement<'_>{fn drop(&mut self){assert!(std::thread::panicking()||self.terminal_is_empty(),"vector retirement requires funded closure");}}"""
assert replacement.count(old)==1
replacement=replacement.replace(old,new)
s=s[:i]+replacement+s[j:]
out=p/'🗑️generated/draw-scene-safe-retirement-dec12.rs';out.write_text(s)
print('candidate',hashlib.sha256(out.read_bytes()).hexdigest())

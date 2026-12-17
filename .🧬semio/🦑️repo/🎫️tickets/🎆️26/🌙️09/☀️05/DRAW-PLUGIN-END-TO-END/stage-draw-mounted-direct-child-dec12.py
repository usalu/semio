"""🧪 Port the scoped child close to the exact mounted scene candidate."""
from pathlib import Path
import hashlib,zipfile
p=Path(__file__).resolve().parent
archive=p/'🗑️generated/draw-mounted-scene-closure-dec12.zip'
source=p/'🗑️generated/draw-scene-direct-child-dec12.rs'
assert hashlib.sha256(archive.read_bytes()).hexdigest()=='097118930ade6b16a7405443f71bc338802fa34a8729fb852b772105bf52555e'
assert hashlib.sha256(source.read_bytes()).hexdigest()=='a2c0befff71bd093dafcdcc4ee45ae05f8731638c2de56967c9098730cca7442'
with zipfile.ZipFile(archive) as z:
 names=[n for n in z.namelist() if n.endswith('🎬️scene/📋️prepare/🦀️.rs')];assert len(names)==1;data=z.read(names[0])
assert hashlib.sha256(data).hexdigest()=='1f68dc92fe05105d61fd242c12984337bea8fa46695432098babc0c40ae1557c'
s=data.decode();q=source.read_text()
marker='enum VectorChildRetirement{Preparation(DocumentSceneRetirement),Trace(DocumentTraceRetirement),Text(DocumentTextRetirement),Boolean(DocumentBooleanRetirement)}'
a=q.index(marker)+len(marker);b=q.index('/// 🎯️ A strictly ascending subset',a);helpers=q[a:b];assert s.count(marker)==1;s=s.replace(marker,marker+helpers)
i=s.index(' pub fn into_retirement(mut self)->(DocumentVectorRetirement');j=s.index(' pub fn cancel(&mut self)',i)
a=q.index(' pub fn into_retirement(mut self)->(DocumentVectorRetirement');b=q.index(' pub fn cancel(&mut self)',a)
method=q[a:b].replace('  let output=','  assert!(self.suspended_snapshot.is_none(),"hydration must return its original snapshot before job retirement");\n  let output=',1)
s=s[:i]+method+s[j:]
i=s.index('#[derive(semio_framework_value::RetireOwned)]\n#[value(send_only)]\nstruct DocumentVectorOwners');j=s.index('#[derive(semio_framework_value::RetireOwned)]\n#[value(send_only)]\n#[doc(hidden)]\npub struct BorrowedVectorOwners',i)
a=q.index('/// 🔐️ Actual private byte ownership closes');b=q.index('#[derive(semio_framework_value::RetireOwned)]\n#[value(send_only)]\n#[doc(hidden)]\npub struct BorrowedVectorOwners',a)
s=s[:i]+q[a:b]+s[j:]
out=p/'🗑️generated/draw-mounted-scene-direct-child-dec12.rs';out.write_text(s);print('candidate',hashlib.sha256(out.read_bytes()).hexdigest())

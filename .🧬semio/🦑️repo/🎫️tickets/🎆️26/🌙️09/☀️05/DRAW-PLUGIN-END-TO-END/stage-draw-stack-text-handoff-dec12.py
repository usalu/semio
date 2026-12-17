"""🔬 Probe reducing the text handoff's Option temporary copies."""
from pathlib import Path
import hashlib
p=Path(__file__).resolve().parent
base=p/'🗑️generated/stack-witness-20261212/split.rs'
assert hashlib.sha256(base.read_bytes()).hexdigest()=='edb861ec1255dfdde89fdab55101f02cf34ce9440738978e958ceb01ad7e2569'
s=base.read_text()
old='let(close,plan)=self.texts.take().ok_or_else(DocumentSceneError::held)?.into_retirement();'
new='let text=self.texts.as_mut().ok_or_else(DocumentSceneError::held)? as *mut DocumentTextJob;let text=unsafe{let value=text.read();std::ptr::write(&mut self.texts,None);value};let(close,plan)=text.into_retirement();'
assert s.count(old)==1
s=s.replace(old,new)
out=p/'🗑️generated/stack-witness-20261212/text-handoff.rs';out.write_text(s)
print('candidate',hashlib.sha256(out.read_bytes()).hexdigest())

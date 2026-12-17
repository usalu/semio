"""🧪 Reduce text handoff temporaries using a safe Option pattern matching."""
from pathlib import Path
import hashlib
p=Path(__file__).resolve().parent
base=p/'🗑️generated/stack-witness-20261212/split.rs'
assert hashlib.sha256(base.read_bytes()).hexdigest()=='edb861ec1255dfdde89fdab55101f02cf34ce9440738978e958ceb01ad7e2569'
s=base.read_text()
old='let(close,plan)=self.texts.take().ok_or_else(DocumentSceneError::held)?.into_retirement();'
new='let Some(text)=self.texts.take() else{return Err(DocumentSceneError::held())};let(close,plan)=text.into_retirement();'
assert s.count(old)==1
s=s.replace(old,new)
out=p/'🗑️generated/stack-witness-20261212/text-safe.rs';out.write_text(s)
print('candidate',hashlib.sha256(out.read_bytes()).hexdigest())

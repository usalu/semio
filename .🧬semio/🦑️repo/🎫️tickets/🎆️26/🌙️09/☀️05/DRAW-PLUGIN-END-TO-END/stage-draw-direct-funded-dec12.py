"""🧪 Try direct funded assembly to avoid nesting a by-value retirement return."""
from pathlib import Path
import hashlib
p=Path(__file__).resolve().parent;base=p/'🗑️generated/draw-mounted-funded-handoff-dec12.rs'
assert hashlib.sha256(base.read_bytes()).hexdigest()=='8f901c2ad626909af68df67684c0cb150422ec21ea7096e3e9508ee24990764c'
s=base.read_text();old='let (closed,plan)=value.take().expect("vector transfer source selected").into_retirement();*retirement=Some(closed);*output=plan;'
new='let Some(mut job)=value.take() else{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"Vector transfer source disappeared"))};let plan=if job.progress.done&&!job.cancelled&&job.failure.is_none(){job.output.take()}else{None};let source=job.source.take();let children=Some(std::mem::take(&mut job.retired_children));let plans=Some(std::mem::take(&mut job.retired_plans));*retirement=Some(DocumentVectorRetirement{source,job,children,plans,close:semio_framework_value::retained_clone::RetainedCloneClose::default()});*output=plan;'
assert s.count(old)==1;s=s.replace(old,new)
out=p/'🗑️generated/draw-mounted-direct-funded-dec12.rs';out.write_text(s);print('candidate',hashlib.sha256(out.read_bytes()).hexdigest())

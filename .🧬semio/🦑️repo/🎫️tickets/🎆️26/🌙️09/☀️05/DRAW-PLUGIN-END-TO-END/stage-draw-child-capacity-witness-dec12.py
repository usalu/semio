"""🧪 Expose child backing capacity to native receipt witnesses."""
from pathlib import Path
import hashlib
p=Path(__file__).resolve().parent
for name,digest,outname in [('draw-scene-safe-retirement-dec12.rs','a0dd0fefee4c7d4cf51897deeedf2b6ab0bd35164e6428bf2b1790a11225153d','draw-scene-base-capacity-witness-dec12.rs'),('draw-scene-direct-child-dec12.rs','a2c0befff71bd093dafcdcc4ee45ae05f8731638c2de56967c9098730cca7442','draw-scene-child-capacity-witness-dec12.rs')]:
 base=p/'🗑️generated'/name
 assert hashlib.sha256(base.read_bytes()).hexdigest()==digest
 s=base.read_text();marker="impl DocumentVectorRetirement<'_>{"
 assert s.count(marker)==1;s=s.replace(marker,marker+"pub fn witness_child_bytes(&self)->usize{self.children.as_ref().map_or(0,|v|v.capacity()*std::mem::size_of::<VectorChildRetirement>())}")
 out=p/'🗑️generated'/outname;out.write_text(s);print(outname,hashlib.sha256(out.read_bytes()).hexdigest())

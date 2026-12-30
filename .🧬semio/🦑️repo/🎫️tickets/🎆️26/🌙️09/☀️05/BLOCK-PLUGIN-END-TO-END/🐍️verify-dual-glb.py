from pathlib import Path
import subprocess, sys
root = Path.cwd()
source = (root / "🧰️framework/🔨️modules/🏗️mesh-engine/🚪️io/💾️binary/🧊️stream/🦀️.rs").read_text()
trait = source[source.index("pub struct GlbAttachment"):source.index("impl GlbSource for crate::MeshData")]
cursor = source[source.index("const TURN_BYTES: usize"):].replace("semio_framework_value::artifact_retire_leaf!(GlbCursor);", "")
harness = r"""
use stream::*;
struct Source { first: Vec<u8>, second: Vec<u8> }
impl GlbSource for Source {
 fn read_work(&self)->u64{1} fn valid_layout(&self)->bool{true} fn vertices(&self)->usize{3} fn indices(&self)->usize{3} fn has_normals(&self)->bool{true}
 fn position(&self,i:usize)->(Option<[f32;3]>,u64){([Some([0.,0.,0.]),Some([1.,0.,0.]),Some([0.,1.,0.])][i],1)}
 fn normal(&self,_:usize)->(Option<[f32;3]>,u64){(Some([0.,0.,1.]),1)}
 fn index(&self,i:usize)->(Option<u32>,u64){(Some(i as u32),1)}
 fn attachment(&self)->Option<GlbAttachment<'_>>{Some(GlbAttachment{name:"SEMIO_brep",bytes:&self.first})}
 fn additional_attachment(&self)->Option<GlbAttachment<'_>>{Some(GlbAttachment{name:"SEMIO_brep_topology",bytes:&self.second})}
}
fn main(){let s=Source{first:vec![1,2,3,4,5],second:vec![6,7,8]};let mut c=GlbCursor::new(&s).unwrap();let mut buf=Vec::new();let mut normals=[[0.;3];3];loop{let mut out=[0];let demand=c.next_copy_demand();let fuel=c.next_work_demand(&s);let r=c.advance(&s,&mut normals,&mut out,1,demand,1,fuel).unwrap();if r.written==1{buf.push(out[0]);}if r.complete{break}}std::fs::write(std::env::args().nth(1).unwrap(),buf).unwrap();}
"""
program = 'const EMPTY_SCENE_JSON: &[u8]=b"{}"; mod stream { use std::fmt::Write; ' + trait + cursor + '} ' + harness
out = root / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END/🗑️generated"
out.mkdir(parents=True, exist_ok=True)
binary = out / "dual-glb-oracle"
cmd = ["repo","tools","exec","--light","rustup","--","run","stable","rustc","--edition=2021","-o",str(binary),"-"]
result = subprocess.run(cmd, input=program, text=True, timeout=30)
if result.returncode: sys.exit(result.returncode)
subprocess.run([str(binary),str(out / "dual-glb.glb")],check=True)
print("PASS real cursor harness; emitted dual GLB")

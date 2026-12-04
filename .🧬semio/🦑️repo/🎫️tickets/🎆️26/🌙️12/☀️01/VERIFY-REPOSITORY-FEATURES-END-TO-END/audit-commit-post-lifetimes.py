"""🧪 Probe the Store callback shape using explicit nested proof lifetimes."""
from pathlib import Path
import subprocess,shutil,tempfile
T=Path(__file__).parent
code=r"""
struct Proof<'a>(&'a i32);
struct Call<'a>{proof:&'a Proof<'a>,plan:&'a mut i32,post:&'a mut i32,recorded:&'a mut bool}
struct Owner;impl Owner{fn drive(&mut self,c:&mut Call<'_>)->Result<bool,()>{let _=(&c.proof,&*c.plan,&*c.post,&*c.recorded);Ok(true)}}
struct Control;impl Control{fn receive(&mut self,invoke:impl FnOnce(&mut Owner,&Proof<'_>)->Result<bool,()>)->Result<bool,()>{let value=0;let proof=Proof(&value);invoke(&mut Owner,&proof)}}
fn run(control:&mut Control,plan:&mut i32,post:&mut i32,recorded:&mut bool)->Result<bool,()>{
 let mut acknowledge=|owner:&mut Owner,proof:&Proof<'_>|owner.drive(&mut Call{plan,post,proof,recorded});
 match true{true=>control.receive(|owner,proof|acknowledge(owner,proof)),false=>control.receive(|owner,proof|acknowledge(owner,proof))}
}
fn main(){assert!(run(&mut Control,&mut 0,&mut 0,&mut false).unwrap());}
"""
with tempfile.TemporaryDirectory(prefix="commit-lifetimes-",dir=T/"🗑️generated") as d:
 d=Path(d);src=d/"law.rs";exe=d/"law";src.write_text(code);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)

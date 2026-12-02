from pathlib import Path
import subprocess
p=Path(__file__).parent
out=p/"🗑️generated"
source=(p/"xml-radix-membership.rs").read_text()
paged=(out/"xml-radix-paged-harness.rs").read_text()
main=paged[paged.index("fn main() {"):]
shim=r"""
struct RealPages { nodes: Vec<Node>, blocked_capacity: bool, blocked_release: bool }
impl RealPages { fn new()->Self { Self { nodes:Vec::new(), blocked_capacity:false, blocked_release:false } } }
impl NodeOwner for RealPages {
 type Error=String;
 type Control<'a>=Grant;
 fn admit(&mut self,g:&mut Grant)->Result<bool,String> { Ok(g.work > 0) }
 fn read(&mut self, i:usize, _:&mut Grant)->Result<Reply<Node>,String> { Ok(Reply::Ready(self.nodes[i])) }
 fn append(&mut self,n:Node,g:&mut Grant)->Result<Reply<usize>,String> { if g.capacity < std::mem::size_of::<Node>() { self.blocked_capacity=true; return Ok(Reply::Pending); } let i=self.nodes.len();self.nodes.push(n);Ok(Reply::Ready(i)) }
 fn link(&mut self,i:usize,side:usize,child:usize,_:&mut Grant)->Result<Reply<()>,String> { assert!(self.nodes[i].children[side].is_none());self.nodes[i].children[side]=Some(child);Ok(Reply::Ready(())) }
 fn close_step(&mut self,g:&mut Grant)->Result<Reply<()>,String> { if g.release < std::mem::size_of::<Node>() && !self.nodes.is_empty() { self.blocked_release=true; return Ok(Reply::Pending); } self.nodes.pop(); Ok(Reply::Ready(())) }
 fn terminal_is_empty(&self)->bool { self.nodes.is_empty() }
}
"""
main=main.replace("real paged radix:","simulated paged radix:")
(out/"xml-radix-model-harness.rs").write_text(source+shim+main)
subprocess.run(["rustc","--edition=2021","-Awarnings",str(out/"xml-radix-model-harness.rs"),"-o",str(out/"xml-radix-model-harness")],check=True)
subprocess.run([str(out/"xml-radix-model-harness")],check=True)

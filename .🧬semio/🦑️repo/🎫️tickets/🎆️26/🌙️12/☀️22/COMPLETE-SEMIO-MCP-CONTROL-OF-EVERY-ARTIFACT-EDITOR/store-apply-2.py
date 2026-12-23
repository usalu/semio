import sys
root=sys.argv[1]
p=root+"🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🔬️probe-document/📥️receiving/🦀️.rs"
s=open(p).read()
def sub(o,n):
    global s
    assert s.count(o)==1,(o,s.count(o)); s=s.replace(o,n)
sub(""" fn close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{""",""" /// ⛽️ One close turn performs its own unit and then the unit its live child quotes.
 fn close_work(&self,body:usize)->Result<u64,ValueError>{
  if self.closed||!self.closing{return Ok(1)}
  let child=if !self.output.terminal_is_empty(){self.output.close_work_demand(body)?}else if !self.parser.terminal_is_empty(){self.parser.close_work_demand(body)?}else{0};
  child.checked_add(1).ok_or_else(||invalid("probe mutation close work overflow"))
 }
 fn close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{""")
sub(""" fn next_computational_work(&self,_body:usize)->Result<u64,ValueError>{Ok(1)}""",""" fn next_computational_work(&self,body:usize)->Result<u64,ValueError>{self.0.close_work(body)}""")
open(p,"w").write(s)

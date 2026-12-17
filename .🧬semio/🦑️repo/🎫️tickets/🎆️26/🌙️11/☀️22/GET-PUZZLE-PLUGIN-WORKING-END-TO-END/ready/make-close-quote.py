# 🛠️ Builds the step (b) drafts: one demand quote per close action. Writes close-quote.framework.new.rs (the retained-clone close file) and close-quote.jobs.new.rs (the puzzle jobs file) plus their .base.md5. Usage: python3 make-close-quote.py <framework close file> <jobs file> <out dir>
import sys, hashlib, os
fw, jobs, out = sys.argv[1:4]
def load(p, name):
    s = open(p).read()
    open(os.path.join(out, name + ".base.md5"), "w").write(hashlib.md5(s.encode()).hexdigest() + "\n")
    return s
s = load(fw, "close-quote.framework.new.rs")
old = "pub fn step_granted(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{let grant=effect.grant();\n        if let Some(owner)=self.retirement.as_ref(){let demand=match factory_ticket_demands(owner,body){Ok(d)=>d,Err(error)=>return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})};"
assert s.count(old) == 1
new = "pub fn step_granted(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{self.step_granted_quoted(body,None,effect)}\n    /// 🪙️ Steps like [`Self::step_granted`] with the demand the caller already quoted for the same `body` against this very owner, so one close action quotes its demand once; a quote for another body, or while a driver owns the close, is ignored and requoted here.\n    pub fn step_granted_quoted(&mut self,body:usize,quoted:Option<(usize,RetirementDemand)>,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{let grant=effect.grant();\n        if let Some(owner)=self.retirement.as_ref(){let demand=match quoted.filter(|(quoted_body,_)|*quoted_body==body&&self.driver.is_empty()){Some((_,demand))=>demand,None=>match factory_ticket_demands(owner,body){Ok(d)=>d,Err(error)=>return crate::RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Err(error.into()),work:0})}};"
open(os.path.join(out, "close-quote.framework.new.rs"), "w").write(s.replace(old, new, 1))
j = load(jobs, "close-quote.jobs.new.rs")
old = "        let quoted = close_census::start();\n        let demand = self.demands(cx.retained_grant().maximum_copy_bytes)?;\n        close_census::quote(quoted);"
assert j.count(old) == 1
j = j.replace(old, "        let body = cx.retained_grant().maximum_copy_bytes;\n        let quoted = close_census::start();\n        let demand = self.demands(body)?;\n        close_census::quote(quoted);\n        let owner_quote = Some((body, demand));", 1)
old = "}else{self.retirement.step_granted(effect.grant().maximum_copy_bytes,effect)}"
assert j.count(old) == 1
j = j.replace(old, "}else{self.retirement.step_granted_quoted(effect.grant().maximum_copy_bytes,owner_quote,effect)}", 1)
open(os.path.join(out, "close-quote.jobs.new.rs"), "w").write(j)

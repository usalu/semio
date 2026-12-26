import sys
p=sys.argv[1]; t=open(p,encoding='utf8').read()
def once(a,b):
    global t
    assert t.count(a)==1,(t.count(a),a[:90]); t=t.replace(a,b)
once("""        if let Some(execution) = self.rewrite_execution.as_mut() {
            execution.begin_close();
        }
""","""        if let Some(rewrite) = self.rewrite.as_mut() {
            rewrite.cancel();
        }
""")
once("""        if let Some(execution) = self.rewrite_execution.as_ref().filter(|execution| !execution.terminal_is_empty()) {
            return execution.close_demands(body);
        }
""","")
once("""        if let Some(execution) = self.rewrite_execution.as_mut().filter(|execution| !execution.terminal_is_empty()) {
            let demand = execution.close_demands(cx.retained_grant().maximum_copy_bytes)?;
            let step = semio_framework_job::close_original_effect_step(cx, demand, |effect| execution.close_step(effect))?;
            return Ok(InteractiveJobCloseStep::Pending { progress: step.progress() });
        }
""","")
once("close_original_retained_step(cx,demand,|_|{self.owners.stage(Puzzle5dImportOwners{","close_original_retained_step(cx,demand,|_|{self.rewrite=None;self.owners.stage(Puzzle5dImportOwners{")
once("            && self.rewrite_execution.as_ref().is_none_or(QueryExecution::terminal_is_empty)\n","            && self.rewrite.is_none()\n")
once("use semio_framework_job::{InteractiveJobCloseStep, StepContext};","use semio_framework_job::StepContext;")
assert 'rewrite_execution' not in t and 'QueryExecution' not in t
open(p,'w',encoding='utf8').write(t); print('written')

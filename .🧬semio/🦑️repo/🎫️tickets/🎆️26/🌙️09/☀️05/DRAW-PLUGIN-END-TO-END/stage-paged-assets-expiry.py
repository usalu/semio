from pathlib import Path
from difflib import unified_diff
ticket=Path(__file__).parent
base=(ticket/"viewer-candidate-assets-json.rs").read_text()
old="""   let g=cx.retained_grant();let body=g.maximum_copy_bytes.min(4096).max(1);let demand=active.close_demands(body)?;
   if cx.fuel_remaining()==0||g.maximum_items==0||g.maximum_depth<demand.depth||g.maximum_copy_bytes<demand.copy_bytes||g.maximum_capacity_bytes<demand.capacity_bytes||g.maximum_release_bytes<demand.release_bytes{return Ok(false)}
   let Some((poll,performed))=cx.with_original_effect(g,|_,effect|active.close_step(body,effect))?else{return Ok(false)};
   let turn=match poll{RetainedWorkPoll::Complete(turn)=>turn,RetainedWorkPoll::Pending{work}=>RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work}};
   if performed>turn.work{return Err(invalid().into())}
   receive_original_retained_work(cx,turn)?;return Ok(false)"""
new="""   while !active.terminal_is_empty()&&!cx.retirement_should_yield(){
    let g=cx.retained_grant();let body=g.maximum_copy_bytes.min(4096).max(1);let demand=active.close_demands(body)?;
    if cx.fuel_remaining()==0||g.maximum_items==0||g.maximum_depth<demand.depth||g.maximum_copy_bytes<demand.copy_bytes||g.maximum_capacity_bytes<demand.capacity_bytes||g.maximum_release_bytes<demand.release_bytes{break}
    let before=cx.retained_progress();let fuel=cx.fuel_remaining();
    let Some((poll,performed))=cx.with_original_effect(g,|_,effect|active.close_step(body,effect))?else{break};
    let turn=match poll{RetainedWorkPoll::Complete(turn)=>turn,RetainedWorkPoll::Pending{work}=>RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work}};
    if performed>turn.work{return Err(invalid().into())}
    receive_original_retained_work(cx,turn)?;
    if before==cx.retained_progress()&&fuel==cx.fuel_remaining(){break}
   }
   return Ok(false)"""
assert base.count(old)==1
text=base.replace(old,new)
(ticket/"viewer-paged-assets-expiry.patch").write_text("".join(unified_diff(base.splitlines(True),text.splitlines(True),fromfile="a/viewer-candidate-assets-json.rs",tofile="b/viewer-candidate-assets-json.rs")))
(ticket/"🗑️generated"/"jpeg-paged"/"candidate-assets-paged.rs").write_text(text)
print("staged funded candidate expiry")

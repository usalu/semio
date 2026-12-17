import assert from 'node:assert/strict';
import {plannedEdits as fields} from './stage-process3d-child-field-migration.mjs';
const row=fields.find(([p])=>p.endsWith('🚪️io/💾️binary/📸️snapshot/🦀️.rs'));assert(row);const [path,before,after]=row;let s=after;
const once=(s,a,b)=>{assert.equal(s.split(a).length,2,a);return s.replace(a,()=>b)};
const candidate='struct Process3dMountedCandidate {\n    workshop: Workshop,\n    stock_id: String,\n    stock_label: String,\n    stock_pose: Pose,\n    stock_payload: Stock,\n    stock_solid: Option<ProcessBrepChild>,\n    steps: Option<ProcessFlowChild>,\n    step_payloads: Vec<ProcessStep>,\n    tool_solids: Vec<ProcessBrepChild>,\n}\n\nimpl Process3dMountedCandidate {\n    fn children_present(&self) -> bool { self.stock_solid.is_some() && self.steps.is_some() }\n}\n\n';
s=once(s,'pub struct Process3dMountedSnapshotOwner {',candidate+'pub struct Process3dMountedSnapshotOwner {');
s=once(s,'candidate: std::mem::ManuallyDrop<Option<Process3dSnapshot>>,','candidate: std::mem::ManuallyDrop<Option<Process3dMountedCandidate>>,');
s=once(s,'let candidate = Process3dSnapshot {','let candidate = Process3dMountedCandidate {');
s=once(s,'stock_solid: crate::snapshot::ProcessBrepChild::new(String::new(), String::new()),','stock_solid: None,');
s=once(s,'steps: crate::snapshot::ProcessFlowChild::new(String::new(), String::new()),','steps: None,');
s=once(s,"fn candidate(&mut self) -> Result<&mut Process3dSnapshot, &'static str>","fn candidate(&mut self) -> Result<&mut Process3dMountedCandidate, &'static str>");
s=once(s,'Some("stock-solid") => candidate.stock_solid = process3d_field(&value)?,','Some("stock-solid") => candidate.stock_solid = Some(process3d_field(&value)?),');
s=once(s,'Some("steps") => candidate.steps = process3d_field(&value)?,','Some("steps") => candidate.steps = Some(process3d_field(&value)?),');
s=once(s,'                self.complete = true;','                if !self.candidate.as_ref().is_some_and(Process3dMountedCandidate::children_present) {\n                    return Err("process3d-mounted.missing-child");\n                }\n                self.complete = true;');
s=once(s,'        self.handed_back = true;\n        self.candidate.take()','        if !self.candidate.as_ref().is_some_and(Process3dMountedCandidate::children_present) { return None; }\n        let candidate = self.candidate.take()?;\n        self.handed_back = true;\n        Some(Process3dSnapshot { workshop: candidate.workshop, stock_id: candidate.stock_id, stock_label: candidate.stock_label, stock_pose: candidate.stock_pose, stock_payload: candidate.stock_payload, stock_solid: candidate.stock_solid.expect("checked stock child"), steps: candidate.steps.expect("checked steps child"), step_payloads: candidate.step_payloads, tool_solids: candidate.tool_solids })');
const test=`
#[cfg(test)]
mod optional_child_laws {
    use super::*;
    use mounted::RetainedTypedPackOwner;

    #[test]
    fn owner_refuses_handoff_until_both_typed_children_are_present() {
        let mut owner = Process3dMountedSnapshotOwner::new().unwrap();
        owner.complete = true;
        assert!(owner.take().is_none());
        owner.candidate().unwrap().stock_solid = Some(ProcessBrepChild::new("stock".into(), "stock-target".into()));
        assert!(owner.take().is_none());
        owner.candidate().unwrap().steps = Some(ProcessFlowChild::new("steps".into(), "steps-target".into()));
        let snapshot = owner.take().expect("both required slots transfer once");
        assert_eq!(snapshot.stock_solid.child_id, "stock");
        assert_eq!(snapshot.steps.child_id, "steps");
        assert!(owner.take().is_none());
        while !owner.close_step() {}
        assert!(owner.terminal_is_empty());
    }

    #[test]
    fn close_settles_when_cancelled_after_one_child() {
        let mut owner = Process3dMountedSnapshotOwner::new().unwrap();
        owner.candidate().unwrap().stock_solid = Some(ProcessBrepChild::new("stock".into(), "stock-target".into()));
        while !owner.close_step() {}
        assert!(owner.terminal_is_empty());
    }
}
`;
s=once(s,'//#endregion 🔖️MountedTypedSnapshotOwner',test+'\n//#endregion 🔖️MountedTypedSnapshotOwner');
export const plannedEdits=[[path,before,s]];
if(import.meta.main)console.log('mounted child slots use Option and require both before publication; dry only');

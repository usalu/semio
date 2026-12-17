import assert from 'node:assert/strict';
import {plannedEdits as mounted} from './stage-process3d-mounted-optional-children.mjs';
const [path,before,after]=mounted[0];let s=after;
const once=(s,a,b)=>{assert.equal(s.split(a).length,2,a);return s.replace(a,()=>b)};
s=once(s,'        if let Some(candidate) = self.candidate.take() {\n            drop(candidate);\n            return false;\n        }',`
        if let Some(candidate) = self.candidate.as_mut() {
            if let Some(machine) = candidate.workshop.machines.last_mut() {
                if let Some(capability) = machine.capabilities.last_mut() {
                    if capability.rules.pop().is_some() { return false; }
                    if capability.parameters.pop().is_some() { return false; }
                    machine.capabilities.pop();
                    return false;
                }
                candidate.workshop.machines.pop();
                return false;
            }
            if candidate.step_payloads.pop().is_some() { return false; }
            if candidate.tool_solids.pop().is_some() { return false; }
        }
        if let Some(candidate) = self.candidate.take() {
            drop(candidate);
            return false;
        }`);
s=once(s,'    string: Option<Process3dMountedString>,\n    complete: bool,','    string: Option<Process3dMountedString>,\n    closing_machine: Option<WorkshopMachine>,\n    closing_capability: Option<Capability>,\n    complete: bool,');
s=once(s,'stack, string: None, complete: false, handed_back: false','stack, string: None, closing_machine: None, closing_capability: None, complete: false, handed_back: false');
s=once(s,'        if let Some(frame) = self.stack.pop() {',`
        if let Some(capability) = self.closing_capability.as_mut() {
            if capability.rules.pop().is_some() { return false; }
            if capability.parameters.pop().is_some() { return false; }
            self.closing_capability.take();
            return false;
        }
        if let Some(machine) = self.closing_machine.as_mut() {
            if let Some(capability) = machine.capabilities.last_mut() {
                if capability.rules.pop().is_some() { return false; }
                if capability.parameters.pop().is_some() { return false; }
                machine.capabilities.pop();
                return false;
            }
            self.closing_machine.take();
            return false;
        }
        if let Some(frame) = self.stack.pop() {`);
s=once(s,`                Process3dMountedFrame::Machine { value, .. } => {
                    if let Some(candidate) = self.candidate.as_mut() {
                        candidate.workshop.machines.push(value);
                    }
                }
                Process3dMountedFrame::Capability { value, .. } => {
                    if let Some(Process3dMountedFrame::Machine { value: machine, .. }) = self.stack.len().checked_sub(2).and_then(|index| self.stack.get_mut(index)) {
                        machine.capabilities.push(value);
                    }
                }`,`                Process3dMountedFrame::Machine { value, .. } => self.closing_machine = Some(value),
                Process3dMountedFrame::Capability { value, .. } => self.closing_capability = Some(value),`);
s=once(s,'self.handed_back && self.candidate.is_none() && self.stack.is_empty() && self.string.is_none()','self.handed_back && self.candidate.is_none() && self.stack.is_empty() && self.string.is_none() && self.closing_machine.is_none() && self.closing_capability.is_none()');
const law=`
    #[test]
    fn cancel_drains_at_most_one_timeline_or_tool_row_per_step() {
        let mut owner = Process3dMountedSnapshotOwner::new().unwrap();
        for id in ["one", "two", "three"] {
            owner.candidate().unwrap().step_payloads.push(ProcessStep { id: id.into(), label: String::new(), input: String::new(), enabled: true, origin: None, measure: ProcessMeasure::Drill { radius: 1.0, depth: 1.0, pose: Pose::default() } });
            owner.candidate().unwrap().tool_solids.push(ProcessBrepChild::new(id.into(), id.into()));
        }
        for remaining in (0..3).rev() { let (done, (allocated, _)) = semio_framework_value_testing_allocator::observe_retirement_allocations(|| owner.close_step()); assert!(!done); assert_eq!(allocated, 0); assert_eq!(owner.candidate().unwrap().step_payloads.len(), remaining); }
        for remaining in (0..3).rev() { let (done, (allocated, _)) = semio_framework_value_testing_allocator::observe_retirement_allocations(|| owner.close_step()); assert!(!done); assert_eq!(allocated, 0); assert_eq!(owner.candidate().unwrap().tool_solids.len(), remaining); }
        while !owner.close_step() {}
        assert!(owner.terminal_is_empty());
    }

`;
s=once(s,'    #[test]\n    fn close_settles_when_cancelled_after_one_child()',law+'    #[test]\n    fn close_settles_when_cancelled_after_one_child()');
export const plannedEdits=[[path,before,s]];
if(import.meta.main)console.log('typed candidate collections drain one row per close step; dry only');

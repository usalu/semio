const fs = require('fs');
const root = '✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/';
const changes = new Map();
function edit(path, before, after) {
  const file = root + path;
  const text = changes.get(file) ?? fs.readFileSync(file, 'utf8');
  if (text.split(before).length !== 2) throw Error(`Anchor missing or ambiguous: ${file}: ${before.slice(0, 100)}`);
  changes.set(file, text.replace(before, after));
}
const steps = '🧬️schema/🧬️mutations/🪜️steps/🦀️.rs';
edit(steps, 'use semio_s_artifact_process_process3d_model::snapshot::{piece_producer, ProcessStep};', 'use semio_s_artifact_process_process3d_model::snapshot::{piece_producer, ProcessMeasure, ProcessStep};');
edit(steps, '//#region 🧩️Modules', `/// 🔎️ Validates non-consuming weld references at their timeline position.
pub fn step_read_fault(steps: &[ProcessStep], stock_id: &str) -> Option<StepInputFault> {
    for (position, step) in steps.iter().enumerate() {
        let ProcessMeasure::SpotWeld { lower_input, .. } = &step.measure else { continue };
        if lower_input == &step.input {
            return Some(("mutation.read-same-input", format!("Step \\\"{}\\\" reads its own consuming input.", step.id)));
        }
        if lower_input != stock_id {
            let Some((producer, _)) = piece_producer(lower_input) else {
                return Some(("mutation.read-unknown", format!("Unknown lower piece \\\"{lower_input}\\\".")));
            };
            if !steps[..position].iter().any(|other| other.id == producer && other.enabled) {
                return Some(("mutation.read-producer-missing", format!("Lower piece \\\"{lower_input}\\\" has no earlier enabled producer.")));
            }
        }
        if let Some(consumer) = steps[..position].iter().find(|other| other.enabled && other.input == *lower_input) {
            return Some(("mutation.read-consumed", format!("Lower piece \\\"{lower_input}\\\" was consumed by step \\\"{}\\\".", consumer.id)));
        }
    }
    None
}

//#region 🧩️Modules`);
edit(steps, '//#region 🧩️Modules', `#[cfg(test)]
mod spot_read_tests {
    use super::*;
    use semio_s_artifact_process_process3d_model::snapshot::{piece_id, Pose};

    fn step(id: &str, input: &str, measure: ProcessMeasure) -> ProcessStep {
        ProcessStep { id: id.into(), label: id.into(), input: input.into(), enabled: true, origin: None, measure }
    }
    fn drill() -> ProcessMeasure { ProcessMeasure::Drill { radius: 1.0, depth: 1.0, pose: Pose::default() } }
    fn weld(lower: &str) -> ProcessMeasure {
        ProcessMeasure::SpotWeld { lower_input: lower.into(), electrode_radius: 1.0, nugget_radius: 1.0, lower_penetration: 1.0, upper_penetration: 1.0, stroke: 1.0, max_stack: 1.0, throat_reach: 1.0, pose: Pose::default() }
    }
    #[test]
    fn read_is_temporal_and_non_consuming() {
        let lower = piece_id("lower", 0);
        let producer = step("lower", "stock", drill());
        let reader = step("weld", "upper", weld(&lower));
        let consumer = step("consume", &lower, drill());
        assert!(step_read_fault(&[producer.clone(), reader.clone(), consumer.clone()], "stock").is_none());
        assert!(step_read_fault(&[producer.clone(), reader.clone(), reader.clone()], "stock").is_none());
        assert_eq!(step_read_fault(&[producer.clone(), consumer, reader.clone()], "stock").unwrap().0, "mutation.read-consumed");
        assert_eq!(step_read_fault(&[reader.clone(), producer.clone()], "stock").unwrap().0, "mutation.read-producer-missing");
        assert_eq!(step_read_fault(&[reader], "stock").unwrap().0, "mutation.read-producer-missing");
        let mut disabled = producer;
        disabled.enabled = false;
        assert_eq!(step_read_fault(&[disabled, step("weld", "upper", weld(&lower))], "stock").unwrap().0, "mutation.read-producer-missing");
        assert_eq!(step_read_fault(&[step("weld", "stock", weld("stock"))], "stock").unwrap().0, "mutation.read-same-input");
    }
}

//#region 🧩️Modules`);
const create = '🧬️schema/🧬️mutations/🌱create-step/🔺️diff/🦀️.rs';
edit(create, '    protocol::MutationOutcome::new(Process3dDiff { step_payloads:', `    let mut timeline = base.step_payloads.clone();
    timeline.insert(at, payload.step.clone());
    if let Some((code, message)) = crate::step_read_fault(&timeline, &base.stock_id) {
        return protocol::MutationOutcome::error(code, message, [payload.step.id.clone()]);
    }
    protocol::MutationOutcome::new(Process3dDiff { step_payloads:`);
const input = '🧬️schema/🧬️mutations/🔌change-step-input/🔺️diff/🦀️.rs';
edit(input, '    protocol::MutationOutcome::new(Process3dDiff { step_payloads:', `    let mut timeline = base.step_payloads.clone();
    timeline[position].input = payload.new_input.clone();
    if let Some((code, message)) = crate::step_read_fault(&timeline, &base.stock_id) {
        return protocol::MutationOutcome::error(code, message, [payload.id.clone()]);
    }
    protocol::MutationOutcome::new(Process3dDiff { step_payloads:`);
const reorder = '🧬️schema/🧬️mutations/🔀reorder-steps/🔺️diff/🦀️.rs';
edit(reorder, '    protocol::MutationOutcome::new(Process3dDiff { step_payloads:', `    if let Some((code, message)) = crate::step_read_fault(&order, &base.stock_id) {
        return protocol::MutationOutcome::error(code, message, [payload.id.clone()]);
    }
    protocol::MutationOutcome::new(Process3dDiff { step_payloads:`);
const measure = '🧬️schema/🧬️mutations/📐replace-step-measure/🔺️diff/🦀️.rs';
edit(measure, '    protocol::MutationOutcome::new(Process3dDiff { step_payloads:', `    let mut timeline = base.step_payloads.clone();
    timeline.iter_mut().find(|step| step.id == payload.id).unwrap().measure = payload.new_measure.clone();
    if let Some((code, message)) = crate::step_read_fault(&timeline, &base.stock_id) {
        return protocol::MutationOutcome::error(code, message, [payload.id.clone()]);
    }
    protocol::MutationOutcome::new(Process3dDiff { step_payloads:`);
const enabled = '🧬️schema/🧬️mutations/🔘change-step-enabled/🔺️diff/🦀️.rs';
edit(enabled, '    protocol::MutationOutcome::new(Process3dDiff { step_payloads:', `    let mut timeline = base.step_payloads.clone();
    timeline.iter_mut().find(|step| step.id == payload.id).unwrap().enabled = payload.new_enabled;
    if let Some((code, message)) = crate::step_read_fault(&timeline, &base.stock_id) {
        return protocol::MutationOutcome::error(code, message, [payload.id.clone()]);
    }
    protocol::MutationOutcome::new(Process3dDiff { step_payloads:`);
const del = '🧬️schema/🧬️mutations/🗑️delete-step/🔺️diff/🦀️.rs';
edit(del, '    protocol::MutationOutcome::new(Process3dDiff { step_payloads:', `    let mut timeline = base.step_payloads.clone();
    timeline.remove(index);
    if let Some((code, message)) = crate::step_read_fault(&timeline, &base.stock_id) {
        return protocol::MutationOutcome::error(code, message, [payload.id.clone()]);
    }
    protocol::MutationOutcome::new(Process3dDiff { step_payloads:`);
const dispatch = '🧬️schema/🧬️mutations/🦀️.rs';
edit(dispatch, '    cursor.map_or(snapshot.step_payloads.len(), |cursor| cursor.min(snapshot.step_payloads.len())).max(after_producer)', `    let after_lower = match &step.measure {
        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::SpotWeld { lower_input, .. } => semio_s_artifact_process_process3d_model::snapshot::piece_producer(lower_input).and_then(|(producer, _)| snapshot.step_payloads.iter().position(|other| other.id == producer)).map_or(0, |position| position + 1),
        _ => 0,
    };
    cursor.map_or(snapshot.step_payloads.len(), |cursor| cursor.min(snapshot.step_payloads.len())).max(after_producer).max(after_lower)`);
const kit = '✏️editor/🧰️kit/🌳️piece-actions/🦀️.rs';
edit(kit, 'piece_producer, Process3dSnapshot, ProcessStep', 'piece_producer, Process3dSnapshot, ProcessMeasure, ProcessStep');
edit(kit, 'snapshot.step_payloads.iter().filter(move |step| piece_producer(&step.input).is_some_and(|(producer, _)| producer == step_id))', 'snapshot.step_payloads.iter().filter(move |step| piece_producer(&step.input).is_some_and(|(producer, _)| producer == step_id) || matches!(&step.measure, ProcessMeasure::SpotWeld { lower_input, .. } if piece_producer(lower_input).is_some_and(|(producer, _)| producer == step_id)))');
edit(kit, '    for child in children_of(snapshot, step_id) {\n        subtree_leaf_first(snapshot, &child.id, into);\n    }\n    into.push(step_id.to_owned());', '    if into.iter().any(|id| id == step_id) { return; }\n    for child in children_of(snapshot, step_id) {\n        subtree_leaf_first(snapshot, &child.id, into);\n    }\n    if !into.iter().any(|id| id == step_id) { into.push(step_id.to_owned()); }');
edit(kit, '        if child.input == first {', '        if child.input == first && !matches!(&child.measure, ProcessMeasure::SpotWeld { lower_input, .. } if piece_producer(lower_input).is_some_and(|(producer, _)| producer == step.id)) {');
const command = '✏️editor/🎮️commands/🪜️step/🦀️.rs';
{
  const file = root + command;
  const text = fs.readFileSync(file, 'utf8');
  const before = 'ProcessMeasure::PlaceMember { pose, .. } => pose,';
  if (text.split(before).length !== 3) throw Error(`Pose anchors changed: ${file}`);
  changes.set(file, text.replaceAll(before, 'ProcessMeasure::PlaceMember { pose, .. } | ProcessMeasure::SpotWeld { pose, .. } => pose,'));
}
edit(command, 'use semio_s_artifact_process_process3d_mut_steps::{step_input_fault, step_order_fault};', 'use semio_s_artifact_process_process3d_mut_steps::{step_input_fault, step_order_fault, step_read_fault};');
edit(command, '            return Ok(Emit::mutations(vec![Process3dMutation::ChangeStepInput', '            let mut changed = steps.clone();\n            changed[from].input = payload.target_id.clone();\n            if step_read_fault(&changed, &snapshot.stock_id).is_some() { return Ok(Emit::default()); }\n            return Ok(Emit::mutations(vec![Process3dMutation::ChangeStepInput');
edit(command, 'if step_order_fault(&moved).is_some() {', 'if step_order_fault(&moved).is_some() || step_read_fault(&moved, &snapshot.stock_id).is_some() {');
edit(command, '        let consumed: Vec<&String> = remapped.iter().flatten().collect();', `        let lower_remapped: Vec<Option<String>> = copied.iter().map(|step| match &step.measure {
            ProcessMeasure::SpotWeld { lower_input, .. } => Some(piece_producer(lower_input).and_then(|(producer, index)| copied.iter().position(|other| other.id == producer).map(|position| piece_id(&fresh_ids[position], index))).unwrap_or_else(|| lower_input.clone())),
            _ => None,
        }).collect();
        let consumed: Vec<&String> = remapped.iter().flatten().collect();`);
edit(command, '        let consumed: Vec<&String> = remapped.iter().flatten().collect();', `        let has_weld = copied.iter().any(|step| matches!(&step.measure, ProcessMeasure::SpotWeld { .. }));
        if has_weld && placement.position.is_some() {
            return Err(ClipboardError::ParseFailed("A spot weld fragment must preserve its authored contact positions".into()));
        }
        let consumed: Vec<&String> = remapped.iter().flatten().collect();`);
edit(command, '            step.id = fresh_ids[offset].clone();', `            step.id = fresh_ids[offset].clone();
            if let ProcessMeasure::SpotWeld { lower_input, .. } = &mut step.measure {
                *lower_input = lower_remapped[offset].clone().unwrap();
            }`);
edit(command, '        let mutations = copied.into_iter().enumerate().map(|(offset, mut step)| {', '        let mutations: Vec<_> = copied.into_iter().enumerate().map(|(offset, mut step)| {');
edit(command, '                _ => [PASTE_OFFSET * k as f64, 0.0, 0.0],', '                _ if has_weld => [0.0, 0.0, 0.0],\n                _ => [PASTE_OFFSET * k as f64, 0.0, 0.0],');
edit(command, '                if placement.position.is_some() || !taken.contains(&step.measure) {', '                if has_weld || placement.position.is_some() || !taken.contains(&step.measure) {');
edit(command, '        let config_mutations = config.resolved_up_to.map(|_| start + count)', `        let mut timeline = snapshot.step_payloads.clone();
        for mutation in &mutations {
            if let Process3dMutation::CreateStep(create) = mutation { timeline.insert(create.index, create.step.clone()); }
        }
        if let Some((_, message)) = step_read_fault(&timeline, &snapshot.stock_id) { return Err(ClipboardError::ParseFailed(message)); }
        let config_mutations = config.resolved_up_to.map(|_| start + count)`);
edit(command, '    /// 📋️ Copies the steps whose ids are in `selected`', `    fn dependency_closure(snapshot: &Process3dSnapshot, selected: &[String]) -> Vec<String> {
        let mut ids = selected.to_vec();
        for step in &snapshot.step_payloads {
            let depends = piece_producer(&step.input).is_some_and(|(producer, _)| ids.iter().any(|id| id == producer)) || matches!(&step.measure, ProcessMeasure::SpotWeld { lower_input, .. } if piece_producer(lower_input).is_some_and(|(producer, _)| ids.iter().any(|id| id == producer));
            if depends && !ids.contains(&step.id) { ids.push(step.id.clone()); }
        }
        ids
    }

    /// 📋️ Copies the steps whose ids are in \`selected\``);
edit(command, '        let steps = snapshot.step_payloads.iter().filter(|step| selected.contains(&step.id)).cloned().collect::<Vec<_>>();', '        let ids = dependency_closure(snapshot, selected);\n        let steps = snapshot.step_payloads.iter().filter(|step| ids.contains(&step.id)).cloned().collect::<Vec<_>>();');
edit(command, '        let removed = snapshot.step_payloads.iter().enumerate().filter(|(_, step)| selected.contains(&step.id)).collect::<Vec<_>>();\n        let mutations = removed.iter().map(|(_, step)| Process3dMutation::DeleteStep(DeleteStep { id: step.id.clone() })).collect();', `        let ids = dependency_closure(snapshot, selected);
        let removed = snapshot.step_payloads.iter().enumerate().filter(|(_, step)| ids.contains(&step.id)).collect::<Vec<_>>();
        let mutations = removed.iter().rev().map(|(_, step)| Process3dMutation::DeleteStep(DeleteStep { id: step.id.clone() })).collect();`);
if (process.argv.includes('--apply')) for (const [file, text] of changes) fs.writeFileSync(file, text);
console.log(`${changes.size} files ${process.argv.includes('--apply') ? 'written' : 'validated'}`);

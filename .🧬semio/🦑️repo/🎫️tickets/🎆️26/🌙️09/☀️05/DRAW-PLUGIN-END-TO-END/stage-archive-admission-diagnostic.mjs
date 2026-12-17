import { resolve, sep } from "node:path";
const root = resolve(process.cwd()) + sep;
const files = [
["🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🏁️close-maintenance/🪜️maintenance-ladder/🦀️.rs",
'            trail(format!("{}{}",unit.trace(),step_letter(&step)));',
'            if matches!(unit,MaintenanceUnit::Stage(14)|MaintenanceUnit::Pressure(14)){if let PluginLifecycleStep::AwaitingInput{reason}= &step{let current=cx.retained_grant();trail(format!("14wait={reason} loan={}/{}/{}/{} context={}/{}/{}/{} yield={} cancel={}",loan.maximum_items,loan.maximum_copy_bytes,loan.maximum_capacity_bytes,loan.maximum_depth,current.maximum_items,current.maximum_copy_bytes,current.maximum_capacity_bytes,current.maximum_depth,cx.should_yield(),cx.is_cancelled()));}}\n            trail(format!("{}{}",unit.trace(),step_letter(&step)));'],
["🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪜️maintenance-ladder/🦀️.rs",
'worker={worker:?} outcome_pending={} resume_pending={}',
'worker={worker:?} admission={:?} pending={:?} idle={:?} outcome_pending={} resume_pending={}'],
["🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪜️maintenance-ladder/🦀️.rs",
'replacement.member_open_detail(), replacement.outcome_pending, replacement.resume_pending,',
'replacement.member_open_detail(), replacement.worker_admission_phase, replacement.session_rejected.as_ref().map(|source| (source.admission_pending(),source.admission_phases())), replacement.worker_idle_since_us, replacement.outcome_pending, replacement.resume_pending,']
];
const staged = new Map();
for (const [path, before, after] of files) {
  const text = staged.get(path) ?? await Bun.file(root + path).text();
  const matches = text.split(before).length - 1;
  if (matches !== 1) throw new Error(`Expected one anchor in ${path}; found ${matches}`);
  staged.set(path,text.replace(before,after));
}
if (process.argv.includes("--apply")) for (const [path, text] of staged) await Bun.write(root + path,text);
console.log(`Validated ${files.length} anchors across ${staged.size} files${process.argv.includes("--apply") ? "; applied" : "; no files changed"}`);

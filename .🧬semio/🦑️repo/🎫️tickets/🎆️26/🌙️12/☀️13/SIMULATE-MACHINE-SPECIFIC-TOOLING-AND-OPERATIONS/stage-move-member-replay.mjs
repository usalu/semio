import assert from "node:assert/strict";
import { readFile,writeFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/", files=[];
async function edit(part, changes){
  const file=root+part, before=await readFile(file,"utf8");
  let after=before;
  for(const [a,z] of changes){assert.equal(after.split(a).length,2,file+" "+a);after=after.replace(a,z);}
  files.push([file,before,after]);
}
await edit("🦀️.rs",[
["pub mod twist_drill;", 'pub mod twist_drill;\n#[path = "🛷️move-member/🦀️.rs"]\npub mod move_member;'],
["pub use evaluation::{twist_drill_plan_at,","pub use evaluation::{move_member_bounds_at, twist_drill_plan_at,"],
["ProcessMeasure::TwistDrill { .. } | ProcessMeasure::BlindRivet","ProcessMeasure::MoveMember { .. } | ProcessMeasure::TwistDrill { .. } | ProcessMeasure::BlindRivet"],
["        ProcessMeasure::BlindRivet { .. } | ProcessMeasure::SpotWeld { .. } | ProcessMeasure::PlaceMember", "        ProcessMeasure::MoveMember { .. } | ProcessMeasure::BlindRivet { .. } | ProcessMeasure::SpotWeld { .. } | ProcessMeasure::PlaceMember"],
[`    let measure = ProcessMeasure::RoutedPass { diameter, depth, path, pose };
    semio_s_artifact_process_process3d_model::snapshot::validate_routed_step(stock_id, solid, stock_pose, input, &measure)?;
    let pose = measure.pose();
    validate_routed_pass(diameter, depth, &path, pose, stock_min, stock_max, bed_min, bed_max)?;`,`    validate_routed_pass(diameter, depth, &path, &pose, stock_min, stock_max, bed_min, bed_max)?;
    let measure = ProcessMeasure::RoutedPass { diameter, depth, path, pose };
    semio_s_artifact_process_process3d_model::snapshot::validate_routed_step(stock_id, solid, stock_pose, input, &measure)?;`],
[" | ProcessMeasure::TwistDrill { pose, .. } => pose,", " | ProcessMeasure::TwistDrill { pose, .. } => pose,\n            ProcessMeasure::MoveMember { .. } => unreachable!(\"move member has no capability recipe\"),"],
]);
await edit("🌳tree/🧮️evaluation/🦀️.rs",[
["use crate::twist_drill::{","use crate::move_member::translated_member_bounds;\nuse crate::twist_drill::{"],
["fn run_step(kernel: &mut Brep,",`
fn movable_member(material: Option<StockMaterial>, certified: bool, bored: bool) -> bool {
    matches!(material, Some(StockMaterial::MildSteel | StockMaterial::Timber)) && (certified || bored)
}

fn joined_member(member: &str, spot: &[SpotJoint], rivet: &[RivetJoint]) -> bool {
    spot.iter().any(|joint| member == joint.lower_member.as_ref() || member == joint.upper_member.as_ref())
        || rivet.iter().any(|joint| member == joint.lower_member.as_ref() || member == joint.upper_member.as_ref() || member == joint.sleeve_member)
}

fn moved_member(kernel: &mut Brep, input: &PieceRecord, offset: [f64; 3]) -> Result<PieceRecord, BrepError> {
    let output = kernel.translate_sync(&input.handle, offset)?;
    let result = (|| {
        kernel.validate_gate_sync(&output)
            .map_err(|issues| BrepError::Operation(format!("translated member boundary: {issues:?}")))?;
        let mut moved = record_of(kernel, output.clone(), input.material)?;
        let tolerance = Brep::annular_drill_tolerance();
        let same = |a: f64, b: f64| (a - b).abs() <= tolerance;
        for (actual, old) in [(moved.bounds.min, input.bounds.min), (moved.bounds.max, input.bounds.max)] {
            if !actual.into_iter().zip(old.into_iter().zip(offset)).all(|(a, (b, d))| same(a, b + d)) {
                return Err(BrepError::Operation("translated member bounds differ from the requested offset".into()));
            }
        }
        if let Some(before) = input.bore {
            let after = kernel.topological_open_bore(output.as_str())
                .filter(|after| {
                    after.origin.into_iter().zip(before.origin.into_iter().zip(offset)).all(|(a,(b,d))| same(a, b + d))
                        && after.center.into_iter().zip(before.center.into_iter().zip(offset)).all(|(a,(b,d))| same(a, b + d))
                        && after.dimensions.into_iter().zip(before.dimensions).all(|(a,b)| same(a,b))
                        && same(after.radius,before.radius)
                }).ok_or_else(|| BrepError::Operation("translated member lost its live through-bore certificate".into()))?;
            moved.bore = Some(after);
        }
        moved.volume = input.volume;
        moved.certified_stock = input.certified_stock;
        Ok(moved)
    })();
    if result.is_err() { kernel.dispose_sync(&output); }
    result
}

fn run_step(kernel: &mut Brep,`],
["    if matches!(measure, ProcessMeasure::TwistDrill { .. }) {",`    if let ProcessMeasure::MoveMember { offset } = measure {
        let moved = moved_member(kernel, input, *offset)?;
        return Ok(StepResult { outputs: vec![moved], component: None, failure: None });
    }
    if matches!(measure, ProcessMeasure::TwistDrill { .. }) {`],
["        ProcessMeasure::TwistDrill { .. } => TreeMeasureKind::TwistDrill,", "        ProcessMeasure::TwistDrill { .. } => TreeMeasureKind::TwistDrill,\n        ProcessMeasure::MoveMember { .. } => TreeMeasureKind::MoveMember,"],
["            let result = if let Err(reason) = validation {",`            let validation = validation.and_then(|()| {
                let ProcessMeasure::MoveMember { offset } = &step.measure else { return Ok(()); };
                let source = &assembly.slots[input];
                let member = source.member_id.as_deref().ok_or("move requires a physical member")?;
                if !movable_member(input_record.material, input_record.certified_stock.is_some(), input_record.bore.is_some()) {
                    return Err("move requires a certified blank or a certified through-bored sheet");
                }
                if joined_member(member, &spot_joints, &rivet_joints) { return Err("joined members cannot move individually"); }
                let occupied = assembly.slots.iter().filter(|slot| slot.consumer.is_none())
                    .map(|slot| [slot.record.bounds.min, slot.record.bounds.max]);
                translated_member_bounds([input_record.bounds.min, input_record.bounds.max], *offset, occupied)
                    .map(|_| ()).ok_or("invalid or obstructed member travel")
            });
            let result = if let Err(reason) = validation {`],
["/// 🌀️ Resolves the selected workpiece",`/// 🛷️ Resolves a live selected member and the bounded move it can make without contact interference.
pub fn move_member_bounds_at(
    scene: &ProcessWorkingScene, cursor: usize, input: &str, offset: [f64; 3],
) -> Result<[[f64; 3]; 2], BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay, scene, Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let piece = tree.leaves().find(|piece| piece.id == input)
                .ok_or_else(|| BrepError::InvalidInput("move input is not a live piece".into()))?;
            let member = piece.member_id().ok_or_else(|| BrepError::InvalidInput("move requires a physical member".into()))?;
            if !movable_member(piece.material, piece.certified_stock.is_some(), piece.bore.is_some()) {
                return Err(BrepError::InvalidInput("move requires a certified blank or a certified through-bored sheet".into()));
            }
            if joined_member(member, &tree.spot_joints, &tree.rivet_joints) {
                return Err(BrepError::InvalidInput("joined members cannot move individually".into()));
            }
            let occupied = tree.leaves().filter(|other| other.id != input).map(|other| other.bounds);
            translated_member_bounds(piece.bounds, offset, occupied)
                .ok_or_else(|| BrepError::InvalidInput("invalid or obstructed member travel".into()))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

/// 🌀️ Resolves the selected workpiece`],
]);
await edit("🌳tree/🦀️.rs", [["    TwistDrill,","    TwistDrill,\n    MoveMember,"]]);
await edit("🧪️tests/🔬️unit/🦀️.rs",[
["mod twist_drill;",'mod twist_drill;\n#[path = "🛷️move-member/🦀️.rs"]\nmod move_member;'],
]);
if(Bun.argv.includes("--apply"))for(const [file,before,after] of files){assert.equal(await readFile(file,"utf8"),before,file);await writeFile(file,after);}
console.log("Verified bounded move member replay and live certificate anchors");

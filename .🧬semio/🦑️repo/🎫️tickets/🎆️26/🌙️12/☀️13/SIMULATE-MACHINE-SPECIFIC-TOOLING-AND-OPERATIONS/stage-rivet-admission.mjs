import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/";
const apply = Bun.argv.includes("--apply");
const edits = [];
async function edit(file, replacements) {
  const name = root + file;
  const before = await readFile(name, "utf8");
  let after = before;
  for (const [needle, update] of replacements) {
    if (after.includes(update)) continue;
    assert.equal(after.split(needle).length, 2, name + ": " + needle);
    after = after.replace(needle, update);
  }
  edits.push([name, before, after]);
}

await edit("🔩️blind-rivet-planning/🦀️.rs", [
  ["/// 🎯️ Requires an uninterrupted aligned opening", `/// 📏️ Bounds axial approach and setting travel against other live member envelopes.
pub fn rivet_access(
    center: [f64; 2], levels: [f64; 2], tool: BlindRivetTool,
    occupied: impl IntoIterator<Item = [[f64; 3]; 2]>,
) -> Option<RivetAccess> {
    let [bottom, top] = levels;
    let [nose, shank, upset, head] = [tool.nose_radius, tool.shank_radius, tool.upset_radius, tool.head_radius];
    if !center.into_iter().chain(levels).all(f64::is_finite) || bottom >= top
        || ![nose, shank, upset, head].into_iter().all(|radius| radius.is_finite() && radius > 0.0) { return None; }
    let mut access = RivetAccess { above: f64::MAX, below: f64::MAX };
    for [min, max] in occupied {
        if !min.into_iter().chain(max).all(f64::is_finite) || (0..3).any(|axis| min[axis] >= max[axis]) { return None; }
        let [dx, dy] = std::array::from_fn(|axis| center[axis] - center[axis].clamp(min[axis], max[axis]));
        let distance = dx.hypot(dy);
        if distance < shank && min[2] < top && max[2] > bottom { return None; }
        if distance < nose.max(head) && max[2] > top {
            access.above = access.above.min((min[2] - top).max(0.0));
        }
        if distance < upset.max(shank) && min[2] < bottom {
            access.below = access.below.min((bottom - max[2]).max(0.0));
        }
    }
    Some(access)
}

/// 🎯️ Requires an uninterrupted aligned opening`],
]);
await edit("🦀️.rs", [
  ["pub mod spot_weld;", "pub mod spot_weld;\n#[path = \"🔩️blind-rivet-planning/🦀️.rs\"]\npub mod blind_rivet;"],
  ["pub use evaluation::{preview_spot_weld_at,", "pub use evaluation::{blind_rivet_plan_at, preview_spot_weld_at,"],
]);
await edit("🌳tree/🧮️evaluation/🦀️.rs", [
  ["use crate::assembly_members::{horizontal_contact_height, member_placement_bounds};", "use crate::assembly_members::{horizontal_contact_height, member_placement_bounds};\nuse crate::blind_rivet::{BlindRivetPlan, BlindRivetTool, RivetSheet, resolve_blind_rivet, rivet_access};"],
  ["/// 🧱️ Proves an independent blank", `/// 🔩️ Resolves a selected pair of distinct live bores and admits the tool against neighboring members.
pub fn blind_rivet_plan_at<'a>(
    scene: &ProcessWorkingScene, cursor: usize, inputs: [&'a str; 2], tool: BlindRivetTool, pose: &Pose,
) -> Result<BlindRivetPlan<'a>, BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay, scene, Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let witness = |id: &str| {
                let piece = tree.leaves().find(|piece| piece.id == id)?;
                Some((piece.member_id.as_ref()?, piece.material?, piece.bore.as_ref()?))
            };
            let (first_member, first_material, first_bore) = witness(inputs[0])
                .ok_or_else(|| BrepError::InvalidInput("first rivet input needs a live certified through-bore".into()))?;
            let (second_member, second_material, second_bore) = witness(inputs[1])
                .ok_or_else(|| BrepError::InvalidInput("second rivet input needs a live certified through-bore".into()))?;
            if first_member == second_member {
                return Err(BrepError::InvalidInput("the rivet must join distinct physical members".into()));
            }
            let first = RivetSheet { id: inputs[0], material: first_material, bore: first_bore };
            let second = RivetSheet { id: inputs[1], material: second_material, bore: second_bore };
            let (lower, upper) = if first_bore.origin[2] < second_bore.origin[2] { (first, second) } else { (second, first) };
            let occupied = tree.leaves().filter(|piece| !inputs.contains(&piece.id.as_str())).map(|piece| piece.bounds);
            let center = [pose.position[0], pose.position[1]];
            let levels = [lower.bore.origin[2], upper.bore.origin[2] + upper.bore.dimensions[2]];
            let access = rivet_access(center, levels, tool, occupied)
                .ok_or_else(|| BrepError::Operation("a neighboring member obstructs the rivet bore".into()))?;
            resolve_blind_rivet(lower, upper, tool, access, pose)
                .ok_or_else(|| BrepError::Operation("rivet requires coaxial through-bores, contact, rated grip and clear setting travel".into()))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

/// 🧱️ Proves an independent blank`],
]);
if (apply) {
  for (const [name, before] of edits) assert.equal(await readFile(name, "utf8"), before, name);
  for (const [name, before, after] of edits) {
    if (before === after) continue;
    assert.equal(await readFile(name, "utf8"), before, name);
    await writeFile(name, after);
  }
}
console.log((apply ? "Applied" : "Verified prospective") + " live blind rivet bore and travel admission");

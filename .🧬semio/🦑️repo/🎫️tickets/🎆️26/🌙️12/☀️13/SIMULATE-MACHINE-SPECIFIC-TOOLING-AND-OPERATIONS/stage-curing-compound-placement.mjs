import assert from "node:assert/strict";
import { readFile as readDisk } from "node:fs/promises";
const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/";
const prefix = globalThis.curingCompoundPrefix;
assert(prefix, "requires staged curing replay");
const files = ["🦀️.rs","🌳tree/🧮️evaluation/🦀️.rs"].map(file => root + file);
const [exports,evalSource] = await Promise.all(files.map(file => prefix.get(file) ?? readDisk(file,"utf8")));
const once = (source,anchor,next) => {
    assert.equal(source.split(anchor).length,2,anchor);
    return source.replace(anchor,() => next);
};
let header = once(exports,"pub use evaluation::{curing_compound_plan_at,","pub use evaluation::{curing_compound_plan_at,curing_compound_placement_at,");
const contextAnchor = "/// 🌘️ Evaluates authored rules against the retained timber and the admitted edge datum.";
header = once(header,contextAnchor,`/// 🧴️ Supplies the certified panel dimensions for installed catalogue rules.
pub fn curing_compound_rule_context(plan: &curing_compound::SprayPlan) -> ValidationContext {
    let [minimum, maximum] = plan.stock;
    let extent = std::array::from_fn(|axis| maximum[axis] - minimum[axis]);
    let center = plan.start;
    let local = [center[0] - (minimum[0] + maximum[0]) * 0.5,
        center[1] - (minimum[1] + maximum[1]) * 0.5, extent[2] * 0.5];
    selected_stock_rule_context(plan.stock).with_placement(PlacementContext::at(extent, local))
}

` + contextAnchor);
const previewAnchor = "/// 🧴️ Resolves the metered spray and recovers the selected member's current membrane state.";
const body = once(evalSource,previewAnchor,`/// 🎯️ Snaps only a bounded render hit on certified fresh concrete to its exact upper plane.
pub fn curing_compound_placement_at(
    scene: &ProcessWorkingScene, cursor: usize, input: &str, mut measure: ProcessMeasure, pointer: [f64; 3],
) -> Result<(ProcessMeasure, crate::curing_compound::SprayPlan), BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result = replay_tree(&mut preview.replay, scene, Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let selected = tree.leaves().find(|piece| piece.id == input)
                .ok_or_else(|| BrepError::InvalidInput("curing compound needs a live fresh concrete member".into()))?;
            let Some((StockMaterial::FreshConcrete, [low, high])) = selected.certified_stock else {
                return Err(BrepError::InvalidInput("curing compound needs certified fresh concrete".into()));
            };
            let tolerance = (8.0 * f32::EPSILON as f64 * high[2].abs().max(1.0)).min((high[2]-low[2])*0.001);
            if !pointer.into_iter().all(f64::is_finite) || (pointer[2] - high[2]).abs() > tolerance
                || (0..2).any(|axis| pointer[axis] < low[axis] || pointer[axis] > high[axis]) {
                return Err(BrepError::InvalidInput("choose a point on the selected panel top face".into()));
            }
            let ProcessMeasure::CuringCompoundSpray { datum, .. } = &mut measure else {
                return Err(BrepError::InvalidInput("expected curing compound spray".into()));
            };
            *datum = [pointer[0], pointer[1], high[2]];
            let occupied = tree.leaves().filter(|piece| piece.id != input).map(|piece| piece.bounds);
            let plan = crate::curing_compound::certified_spray(selected.certified_stock, &measure, occupied, &selected.membrane_coats)
                .map_err(|reason| BrepError::InvalidInput(reason.into()))?;
            Ok((measure, plan))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

` + previewAnchor);
const edits = [[files[0],exports,header],[files[1],evalSource,body]];
for (const [path,,value] of edits) {
    const fmt = Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt", "--edition", "2024", "--config", "skip_children=true", "--emit", "stdout"], {
        stdin: Buffer.from(value), stdout: "ignore", stderr: "pipe",
    });
    assert.equal(fmt.exitCode,0,path+" "+fmt.stderr.toString());
}
export const plannedEdits = edits;
console.log("Curing compound canonical pointer and selected-stock rule evaluation staged.");

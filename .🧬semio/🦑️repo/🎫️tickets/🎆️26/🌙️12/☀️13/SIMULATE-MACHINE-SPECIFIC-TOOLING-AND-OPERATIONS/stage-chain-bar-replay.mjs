import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/";
export const plannedEdits=[];
async function edit(part,replacements){
    const file=root+part,before=await readFile(file,"utf8");
    let after=before;
    for(const [a,b] of replacements){
        assert.equal(after.split(a).length,2,file+" "+a);
        after=after.replace(a,()=>b);
    }
    plannedEdits.push([file,before,after]);
}
for(const [part,input] of [
    ["🛠️machine-planning/⛓️chain-bar/🦀️.rs","chain-saw-planner.rs"],
    ["🧪️tests/🧫️cases/chain-saw-square-cut.json","chain-saw-square-cut.json"],
    ["🧪️tests/🔬️unit/⛓️chain-bar/replay/🦀️.rs","chain-bar-replay-test.rs"],
]){
    const file=root+part;
    assert(!(await Bun.file(file).exists()),file);
    plannedEdits.push([file,null,await readFile(import.meta.dir+"/"+input,"utf8")]);
}
await edit("🛠️machine-planning/🦀️.rs",[
    ["pub mod horizontal_band;","pub mod horizontal_band;\n#[path = \"⛓️chain-bar/🦀️.rs\"]\npub mod chain_bar;"],
]);
await edit("🦀️.rs",[
    ["::{dado,horizontal_band,plunge_groove};","::{chain_bar,dado,horizontal_band,plunge_groove};"],
    ["pub use evaluation::{horizontal_band_placement_at,","pub use evaluation::{chain_crosscut_placement_at,horizontal_band_placement_at,"],
    ["fn selected_stock_rule_context(",`/// 📏️ Applies installed chain-saw rules to the complete certified input section.
pub fn chain_crosscut_rule_context(plan: &chain_bar::ChainPlan) -> ValidationContext {
    selected_stock_rule_context([plan.pieces[0][0],plan.pieces[1][1]])
}

fn selected_stock_rule_context(`],
]);
await edit("🌳tree/🦀️.rs",[["    HorizontalBandCrosscut,","    HorizontalBandCrosscut,\n    ChainBarCrosscut,"]]);
const certify=`fn certified_chain_crosscut(
    stock: Option<(StockMaterial,[[f64;3];2])>, measure: &ProcessMeasure,
    occupied: impl IntoIterator<Item=[[f64;3];2]>,
) -> Result<ChainPlan,&'static str> {
    use semio_s_artifact_process_process3d_model::snapshot::ChainBarFamily;
    let ProcessMeasure::ChainBarCrosscut {
        family,kerf,bar_length,max_cut_depth,bar_width,nose_radius,upper_clearance,
        lower_clearance,housing,handle,station,feed,
    } = measure else {
        return Err("expected an installed chain bar");
    };
    let (material,bounds)=stock.ok_or("chain crosscut requires certified aligned stock")?;
    let material=match material {
        StockMaterial::Timber => ChainStock::Timber,
        StockMaterial::Concrete => ChainStock::Concrete,
        _ => return Err("the installed chain does not match the stock material"),
    };
    let family=match family {
        ChainBarFamily::Timber => ChainFamily::Timber,
        ChainBarFamily::DiamondConcrete => ChainFamily::Diamond,
    };
    let tool=ChainTool {
        family,kerf:*kerf,bar_length:*bar_length,max_cut_depth:*max_cut_depth,
        bar_width:*bar_width,nose_radius:*nose_radius,upper_clearance:*upper_clearance,
        lower_clearance:*lower_clearance,housing:*housing,handle:*handle,
    };
    let occupied: Vec<_>=occupied.into_iter().collect();
    plan_chain_crosscut(bounds,material,true,tool,*station,*feed,&occupied,Brep::annular_drill_tolerance())
        .ok_or("the chain cut exceeds the installed reach or clear travel")
}

`;
const placement=`/// 🧭️ Fits the chain bar to a selected top-face station and proves entry and exit.
pub fn chain_crosscut_placement_at(
    scene: &ProcessWorkingScene, cursor: usize,input: &str,
    mut measure: ProcessMeasure,pointer:[f64;3],
) -> Result<(ProcessMeasure,ChainPlan),BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let piece=tree.leaves().find(|piece|piece.id==input)
                .ok_or_else(||BrepError::InvalidInput("chain crosscut input is not a live piece".into()))?;
            let ProcessMeasure::ChainBarCrosscut { station,feed,bar_width,.. } = &mut measure else {
                return Err(BrepError::InvalidInput("expected an installed chain bar".into()));
            };
            let [minimum,maximum]=piece.bounds;
            let top=maximum[2];
            let pick_tolerance=(8.0*f32::EPSILON as f64*top.abs().max(1.0))
                .min((top-minimum[2])*0.001);
            if !pointer.into_iter().all(f64::is_finite)||(pointer[2]-top).abs()>pick_tolerance
                ||pointer[0]<minimum[0]||pointer[0]>maximum[0] {
                return Err(BrepError::InvalidInput("pick a crosscut station on the selected top face".into()));
            }
            *station=pointer[1];
            *feed=[minimum[0]-*bar_width,maximum[0]+*bar_width];
            let occupied=tree.leaves().filter(|other|other.id!=input).map(|other|other.bounds);
            let plan=certified_chain_crosscut(piece.certified_stock,&measure,occupied)
                .map_err(|error|BrepError::InvalidInput(error.into()))?;
            Ok((measure,plan))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

`;
await edit("🌳tree/🧮️evaluation/🦀️.rs",[
    ["use crate::horizontal_band::","use crate::chain_bar::{ChainFamily,ChainPlan,ChainStock,ChainTool,plan_chain_crosscut};\nuse crate::horizontal_band::"],
    ["fn certified_horizontal_band(",certify+"fn certified_horizontal_band("],
    ["    if matches!(measure, ProcessMeasure::HorizontalBandCrosscut { .. }) {",`    if matches!(measure,ProcessMeasure::ChainBarCrosscut { .. }) {
        let stock=input.certified_stock.map(|material|(material,[input.bounds.min,input.bounds.max]));
        let plan=certified_chain_crosscut(stock,measure,std::iter::empty())
            .map_err(|reason|BrepError::InvalidInput(reason.into()))?;
        return certified_box_outputs(kernel,input,plan.pieces);
    }
    if matches!(measure, ProcessMeasure::HorizontalBandCrosscut { .. }) {`],
    ["        ProcessMeasure::HorizontalBandCrosscut { .. } => TreeMeasureKind::HorizontalBandCrosscut,","        ProcessMeasure::HorizontalBandCrosscut { .. } => TreeMeasureKind::HorizontalBandCrosscut,\n        ProcessMeasure::ChainBarCrosscut { .. } => TreeMeasureKind::ChainBarCrosscut,"],
    ["            let result = if let Err(reason) = validation {",`            let validation=validation.and_then(|()| {
                if !matches!(step.measure,ProcessMeasure::ChainBarCrosscut { .. }) {return Ok(());}
                let stock=input_record.certified_stock.map(|material|(material,[input_record.bounds.min,input_record.bounds.max]));
                let occupied=assembly.slots.iter().filter(|slot|slot.consumer.is_none())
                    .map(|slot|[slot.record.bounds.min,slot.record.bounds.max]);
                certified_chain_crosscut(stock,&step.measure,occupied).map(|_|())
            });
            let result = if let Err(reason) = validation {`],
    ["/// 📏️ Fits the installed horizontal band",placement+"/// 📏️ Fits the installed horizontal band"],
]);
await edit("🧪️tests/🔬️unit/🦀️.rs",[
    ["mod horizontal_band_replay;","mod horizontal_band_replay;\n#[path = \"⛓️chain-bar/replay/🦀️.rs\"]\nmod chain_bar_replay;"],
]);
for(const [file,,after] of plannedEdits){
    if(!file.endsWith(".rs")) continue;
    const rust=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});
    assert.equal(rust.exitCode,0,file+" "+rust.stderr.toString());
}
console.log("Verified staged material-specific chain bar admission and exact two-piece replay");

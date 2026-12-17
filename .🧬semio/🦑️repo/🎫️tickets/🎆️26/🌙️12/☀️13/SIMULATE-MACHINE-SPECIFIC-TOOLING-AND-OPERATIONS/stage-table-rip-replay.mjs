import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/";
const fields=Object.keys(JSON.parse(await readFile(import.meta.dir+"/table-rip-cut.json","utf8")).cases[0].tool).map(x=>x.replace(/[A-Z]/g,c=>"_"+c.toLowerCase()));
const names=fields.join(","),deref=fields.map(x=>x+":*"+x).join(",");
export const plannedEdits=[];
async function edit(part,replacements){const file=root+part,before=await readFile(file,"utf8");let after=before;for(const [a,b] of replacements){assert.equal(after.split(a).length,2,file+" "+a);after=after.replace(a,()=>b)}plannedEdits.push([file,before,after]);}
for(const [part,input] of [["🛠️machine-planning/🪚️table-rip/🦀️.rs","table-rip-planner.rs"],["🧪️tests/🧫️cases/table-rip-cut.json","table-rip-cut.json"],["🧪️tests/🔬️unit/🪚️table-rip/replay/🦀️.rs","table-rip-replay-test.rs"]]){const file=root+part;assert(!(await Bun.file(file).exists()),file);plannedEdits.push([file,null,await readFile(import.meta.dir+"/"+input,"utf8")]);}
await edit("🛠️machine-planning/🦀️.rs",[["pub mod chain_bar;","pub mod chain_bar;\n#[path = \"🪚️table-rip/🦀️.rs\"]\npub mod table_rip;"]]);
await edit("🦀️.rs",[["::{chain_bar,cold_saw,dado,diamond_wire,horizontal_band,plunge_groove};","::{chain_bar,cold_saw,dado,diamond_wire,horizontal_band,plunge_groove,table_rip};"],["pub use evaluation::{cold_saw_placement_at,chain_crosscut_placement_at,","pub use evaluation::{table_rip_placement_at,cold_saw_placement_at,chain_crosscut_placement_at,"],["fn selected_stock_rule_context(",`/// 📏️ Applies installed rip rules to the complete certified input section.
pub fn table_rip_rule_context(plan: &table_rip::RipPlan) -> ValidationContext {
    selected_stock_rule_context([plan.pieces[0][0],plan.pieces[1][1]])
}

fn selected_stock_rule_context(`]]);
await edit("🌳tree/🦀️.rs",[["    ChainBarCrosscut,","    ChainBarCrosscut,\n    TableRip,"]]);
const certify=`fn certified_table_rip(
    stock: Option<(StockMaterial,[[f64;3];2])>, measure: &ProcessMeasure,
    occupied: impl IntoIterator<Item=[[f64;3];2]>,
) -> Result<RipPlan,&'static str> {
    let ProcessMeasure::TableRip { ${names},station,fence,feed }=measure else {
        return Err("expected an installed table rip");
    };
    let (material,bounds)=stock.ok_or("table rip requires certified aligned timber")?;
    let tool=RipTool { ${deref} };
    let pass=RipPass { station:*station,fence:*fence,feed:*feed };
    let occupied:Vec<_>=occupied.into_iter().collect();
    plan_rip(bounds,material==StockMaterial::Timber,tool,pass,&occupied,Brep::annular_drill_tolerance())
        .ok_or("the table rip exceeds calibrated fit, support, or clearance")
}

`;
const placement=`/// 🧭️ Fits the upright rip blade at a selected top-face station.
pub fn table_rip_placement_at(
    scene:&ProcessWorkingScene,cursor:usize,input:&str,
    mut measure:ProcessMeasure,pointer:[f64;3],
) -> Result<(ProcessMeasure,RipPlan),BrepError> {
    ProcessPreviewReplay::shared(|preview| {
        let result=replay_tree(&mut preview.replay,scene,Some(cursor)).and_then(|tree| {
            tree.require_no_failure()?;
            let piece=tree.leaves().find(|piece|piece.id==input)
                .ok_or_else(||BrepError::InvalidInput("table rip input is not a live piece".into()))?;
            let ProcessMeasure::TableRip { station,fence,feed,radius,exposure,knife_gap,knife_length,.. }=&mut measure else {
                return Err(BrepError::InvalidInput("expected an installed table rip".into()));
            };
            let [minimum,maximum]=piece.bounds;
            let top=maximum[2];
            let pick_tolerance=(8.0*f32::EPSILON as f64*top.abs().max(1.0)).min((top-minimum[2])*0.001);
            if !pointer.into_iter().all(f64::is_finite)||(pointer[2]-top).abs()>pick_tolerance
                ||pointer[0]<minimum[0]||pointer[0]>maximum[0] {
                return Err(BrepError::InvalidInput("pick a rip station on the selected top face".into()));
            }
            let reach=(*exposure*(2.0**radius-*exposure)).sqrt();
            let clearance=2.0*Brep::annular_drill_tolerance();
            *station=pointer[1];*fence=maximum[1];
            *feed=[minimum[0]-reach-clearance,maximum[0]+reach+*knife_gap+*knife_length+clearance];
            let occupied=tree.leaves().filter(|other|other.id!=input).map(|other|other.bounds);
            let plan=certified_table_rip(piece.certified_stock,&measure,occupied)
                .map_err(|error|BrepError::InvalidInput(error.into()))?;
            Ok((measure,plan))
        });
        preview.replay.retire_unreferenced();
        result
    })
}

`;
await edit("🌳tree/🧮️evaluation/🦀️.rs",[
 ["use crate::chain_bar::","use crate::table_rip::{RipPass,RipPlan,RipTool,plan_rip};\nuse crate::chain_bar::"],
 ["fn certified_chain_crosscut(",certify+"fn certified_chain_crosscut("],
 ["    if matches!(measure,ProcessMeasure::ChainBarCrosscut { .. }) {",`    if matches!(measure,ProcessMeasure::TableRip { .. }) {
        let stock=input.certified_stock.map(|material|(material,[input.bounds.min,input.bounds.max]));
        let plan=certified_table_rip(stock,measure,std::iter::empty())
            .map_err(|reason|BrepError::InvalidInput(reason.into()))?;
        return certified_box_outputs(kernel,input,plan.pieces);
    }
    if matches!(measure,ProcessMeasure::ChainBarCrosscut { .. }) {`],
 ["        ProcessMeasure::ChainBarCrosscut { .. } => TreeMeasureKind::ChainBarCrosscut,","        ProcessMeasure::ChainBarCrosscut { .. } => TreeMeasureKind::ChainBarCrosscut,\n        ProcessMeasure::TableRip { .. } => TreeMeasureKind::TableRip,"],
 ["            let result = if let Err(reason) = validation {",`            let validation=validation.and_then(|()| {
                if !matches!(step.measure,ProcessMeasure::TableRip { .. }) {return Ok(());}
                let stock=input_record.certified_stock.map(|material|(material,[input_record.bounds.min,input_record.bounds.max]));
                let occupied=assembly.slots.iter().filter(|slot|slot.consumer.is_none())
                    .map(|slot|[slot.record.bounds.min,slot.record.bounds.max]);
                certified_table_rip(stock,&step.measure,occupied).map(|_|())
            });
            let result = if let Err(reason) = validation {`],
 ["/// 🧭️ Fits the chain bar",placement+"/// 🧭️ Fits the chain bar"]
]);
await edit("🧪️tests/🔬️unit/🦀️.rs",[["mod chain_bar_replay;","mod chain_bar_replay;\n#[path = \"🪚️table-rip/replay/🦀️.rs\"]\nmod table_rip_replay;"]]);
for(const [file,,after] of plannedEdits){if(!file.endsWith(".rs"))continue;const rust=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});assert.equal(rust.exitCode,0,file+" "+rust.stderr.toString());}
assert(!Bun.argv.includes("--apply"),"Dry-run only");
console.log("Table rip planner and certified replay staged; no production writes.");

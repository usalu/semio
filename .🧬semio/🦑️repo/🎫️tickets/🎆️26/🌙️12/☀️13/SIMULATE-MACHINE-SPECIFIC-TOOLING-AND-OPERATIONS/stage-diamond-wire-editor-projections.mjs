import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
export const plannedEdits=[];
const once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,"anchor: "+a);return s.replace(a,b)};
async function edit(part,fn){const file=root+part,before=await readFile(file,"utf8"),after=fn(before);assert.notEqual(before,after);plannedEdits.push([file,before,after]);}
await edit("🎮️commands/🔎️inspector/🦀️.rs",t=>{const a=' | ProcessMeasure::ChainBarCrosscut { .. }';assert.equal(t.split(a).length,4);return t.replaceAll(a,a+' | ProcessMeasure::DiamondWireCrosscut { .. }')});
await edit("📌️panels/🛍️catalogue/🦀️.rs",t=>{
 const a='    let geometry_checked = spot_weld || blind_rivet || twist_drill || dado || plunge || horizontal_band || chain;';
 t=once(t,a,'    let wire = matches!(&capability.recipe,MeasureRecipe::DiamondWireCrosscut { .. });\n    let geometry_checked = spot_weld || blind_rivet || twist_drill || dado || plunge || horizontal_band || chain || wire;');
 const b='    if chain { summary = format!("{} · {summary}", labels.chain_pick.as_str()); }';
 return once(t,b,b+'\n    if wire { summary = format!("{} · {summary}", labels.wire_pick.as_str()); }');
});
await edit("📌️panels/🗿️artifact/🦀️.rs",t=>{
 let a='            ProcessMeasure::ChainBarCrosscut { .. } => TreeMeasureKind::ChainBarCrosscut,';
 t=once(t,a,a+'\n            ProcessMeasure::DiamondWireCrosscut { .. } => TreeMeasureKind::DiamondWireCrosscut,');
 a='        TreeMeasureKind::ChainBarCrosscut => "scissors",';
 return once(t,a,a+'\n        TreeMeasureKind::DiamondWireCrosscut => "scissors",');
});
await edit("📌️panels/👁️preview/🦀️.rs",t=>{
 const a='        ProcessMeasure::ChainBarCrosscut {bar_length,kerf,station,..} =>';
 const i=t.indexOf(a);assert(i>=0);
 return t.slice(0,i)+'        ProcessMeasure::DiamondWireCrosscut {wire_diameter,wire_span,station,..} => format!("Ø {} mm · {} mm · X {} mm",millimetres(*wire_diameter),millimetres(*wire_span),millimetres(*station)),\n'+t.slice(i);
});
await edit("📌️panels/🔍️inspection/🦀️.rs",t=>{
 const a='        ProcessMeasure::ChainBarCrosscut {family:_,kerf,bar_length,max_cut_depth,bar_width,nose_radius,upper_clearance,lower_clearance,housing,handle,station,feed} => {';
 const z=`        ProcessMeasure::DiamondWireCrosscut {wire_diameter,wire_span,max_section,guide_offset,return_offset,approach_clearance,exit_clearance,guide_pitch_radius,drive_pitch_radius,guide_width,drive_width,side_clearance,rail_half_width,drive_housing,station} => {
            for (id,en,de,value) in [
                ("diameter","Wire diameter","Seildurchmesser",*wire_diameter),("span","Maximum wire span","Maximale Seilspanne",*wire_span),
                ("section","Maximum section","Maximaler Querschnitt",*max_section),("guide-offset","Guide offset","Führungsabstand",*guide_offset),
                ("return-offset","Return offset","Rücklaufabstand",*return_offset),("approach","Approach clearance","Anfahrabstand",*approach_clearance),
                ("exit","Exit clearance","Austrittsabstand",*exit_clearance),("guide-radius","Guide pitch radius","Führungswirkradius",*guide_pitch_radius),
                ("drive-radius","Drive pitch radius","Antriebswirkradius",*drive_pitch_radius),("guide-width","Guide width","Führungsbreite",*guide_width),
                ("drive-width","Drive width","Antriebsbreite",*drive_width),("side","Side clearance","Seitlicher Freiraum",*side_clearance),
                ("rail","Rail half-width","Halbe Schienenbreite",*rail_half_width),("housing-x","Motor housing X","Motorgehäuse X",drive_housing[0]),
                ("housing-y","Motor housing Y","Motorgehäuse Y",drive_housing[1]),("housing-z","Motor housing Z","Motorgehäuse Z",drive_housing[2]),
                ("station","Cut station X","Trennstelle X",*station),
            ] {push_field(&mut fields,format!("process3d-play-inspector.step.wire-{id}"),if labels.is_de(){de}else{en},value);}
        }
`;
 return once(t,a,z+a);
});
for(const [path,,after] of plannedEdits){const r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,path+" "+r.stderr.toString());}
console.log("Diamond wire catalogue, inspector, tree and readout staged across "+plannedEdits.length+" files; no production writes.");

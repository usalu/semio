import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
export const plannedEdits=[];
const once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,"anchor: "+a);return s.replace(a,b)};
async function edit(part,fn){const file=root+part,before=await readFile(file,"utf8"),after=fn(before);assert.notEqual(before,after);plannedEdits.push([file,before,after]);}
await edit("🎮️commands/🔎️inspector/🦀️.rs",t=>{const a=' | ProcessMeasure::PlungeGroove { .. }';assert.equal(t.split(a).length,4);return t.replaceAll(a,a+' | ProcessMeasure::HorizontalBandCrosscut { .. }')});
await edit("📌️panels/🛍️catalogue/🦀️.rs",t=>{let a='    let geometry_checked = spot_weld || blind_rivet || twist_drill || dado || plunge;';t=once(t,a,'    let horizontal_band = matches!(&capability.recipe,MeasureRecipe::HorizontalBandCrosscut { .. });\n    let geometry_checked = spot_weld || blind_rivet || twist_drill || dado || plunge || horizontal_band;');a='    if plunge { summary = format!("{} · {summary}", labels.requires_timber_stock.as_str()); }';return once(t,a,a+'\n    if horizontal_band { summary = format!("{} · {summary}", labels.horizontal_band_pick.as_str()); }')});
await edit("📌️panels/🗿️artifact/🦀️.rs",t=>{let a='            ProcessMeasure::PlungeGroove { .. } => TreeMeasureKind::PlungeGroove,';t=once(t,a,a+'\n            ProcessMeasure::HorizontalBandCrosscut { .. } => TreeMeasureKind::HorizontalBandCrosscut,');a='        TreeMeasureKind::PlungeGroove => "circle",';return once(t,a,a+'\n        TreeMeasureKind::HorizontalBandCrosscut => "scissors",')});
await edit("📌️panels/👁️preview/🦀️.rs",t=>{let a='        ProcessMeasure::PlungeGroove {radius,kerf,depth,start,end,..} =>';let i=t.indexOf(a);assert(i>=0);return t.slice(0,i)+'        ProcessMeasure::HorizontalBandCrosscut {kerf,max_cut_height,station,..} => format!("{} mm · {} mm · X {} mm",millimetres(*kerf),millimetres(*max_cut_height),millimetres(*station)),\n'+t.slice(i)});
await edit("📌️panels/🔍️inspection/🦀️.rs",t=>{let a='        ProcessMeasure::PlungeGroove {radius,kerf,depth,min_web,travel,start,end} => {';let z=`        ProcessMeasure::HorizontalBandCrosscut {kerf,blade_width,throat_depth,max_cut_height,minimum_clamp_length,minimum_offcut_length,approach_clearance,station} => {
            for (id,en,de,value) in [
                ("kerf","Kerf","Schnittfuge",*kerf),("blade-width","Blade width","Bandbreite",*blade_width),
                ("throat","Throat depth","Ausladung",*throat_depth),("height","Maximum cut height","Maximale Schnitthöhe",*max_cut_height),
                ("clamp","Minimum clamp length","Minimale Spannlänge",*minimum_clamp_length),("offcut","Minimum offcut","Minimaler Abschnitt",*minimum_offcut_length),
                ("clearance","Approach clearance","Anfahrabstand",*approach_clearance),("station","Cut station X","Trennstelle X",*station),
            ] {push_field(&mut fields,format!("process3d-play-inspector.step.horizontal-band-{id}"),if labels.is_de(){de}else{en},value);}
        }
`;return once(t,a,z+a)});
for(const [path,,after] of plannedEdits){const r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,path+" "+r.stderr.toString());}
console.log("Horizontal band editor panels and inspector prospective edits verified in "+plannedEdits.length+" files; no production writes.");

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
export const plannedEdits=[];
const once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,"anchor: "+a);return s.replace(a,b)};
async function edit(part,fn){const file=root+part,before=await readFile(file,"utf8"),after=fn(before);assert.notEqual(before,after);plannedEdits.push([file,before,after]);}
await edit("🎮️commands/🔎️inspector/🦀️.rs",t=>{const a=' | ProcessMeasure::HorizontalBandCrosscut { .. }';assert.equal(t.split(a).length,4);return t.replaceAll(a,a+' | ProcessMeasure::ChainBarCrosscut { .. }')});
await edit("📌️panels/🛍️catalogue/🦀️.rs",t=>{
 const a='    let geometry_checked = spot_weld || blind_rivet || twist_drill || dado || plunge || horizontal_band;';
 t=once(t,a,'    let chain = matches!(&capability.recipe,MeasureRecipe::ChainBarCrosscut { .. });\n    let geometry_checked = spot_weld || blind_rivet || twist_drill || dado || plunge || horizontal_band || chain;');
 const b='    if horizontal_band { summary = format!("{} · {summary}", labels.horizontal_band_pick.as_str()); }';
 return once(t,b,b+'\n    if chain { summary = format!("{} · {summary}", labels.chain_pick.as_str()); }');
});
await edit("📌️panels/🗿️artifact/🦀️.rs",t=>{
 let a='            ProcessMeasure::HorizontalBandCrosscut { .. } => TreeMeasureKind::HorizontalBandCrosscut,';
 t=once(t,a,a+'\n            ProcessMeasure::ChainBarCrosscut { .. } => TreeMeasureKind::ChainBarCrosscut,');
 a='        TreeMeasureKind::HorizontalBandCrosscut => "scissors",';
 return once(t,a,a+'\n        TreeMeasureKind::ChainBarCrosscut => "scissors",');
});
await edit("📌️panels/👁️preview/🦀️.rs",t=>{
 const a='        ProcessMeasure::HorizontalBandCrosscut {kerf,max_cut_height,station,..} =>';
 const i=t.indexOf(a);assert(i>=0);
 return t.slice(0,i)+'        ProcessMeasure::ChainBarCrosscut {bar_length,kerf,station,..} => format!("{} mm · {} mm · Y {} mm",millimetres(*bar_length),millimetres(*kerf),millimetres(*station)),\n'+t.slice(i);
});
await edit("📌️panels/🔍️inspection/🦀️.rs",t=>{
 const a='        ProcessMeasure::HorizontalBandCrosscut {kerf,blade_width,throat_depth,max_cut_height,minimum_clamp_length,minimum_offcut_length,approach_clearance,station} => {';
 const z=`        ProcessMeasure::ChainBarCrosscut {family:_,kerf,bar_length,max_cut_depth,bar_width,nose_radius,upper_clearance,lower_clearance,housing,handle,station,feed} => {
            for (id,en,de,value) in [
                ("kerf","Kerf","Schnittfuge",*kerf),("bar-length","Bar length","Schwertlänge",*bar_length),
                ("depth","Maximum cut depth","Maximale Schnitttiefe",*max_cut_depth),("bar-width","Bar width","Schwertbreite",*bar_width),
                ("nose","Nose radius","Spitzenradius",*nose_radius),("upper","Upper clearance","Oberer Freiraum",*upper_clearance),
                ("lower","Lower clearance","Unterer Freiraum",*lower_clearance),("station","Cut station Y","Trennstelle Y",*station),
                ("feed-start","Feed start X","Vorschubanfang X",feed[0]),("feed-end","Feed end X","Vorschubende X",feed[1]),
                ("housing-x","Housing X","Gehäuse X",housing[0]),("housing-y","Housing Y","Gehäuse Y",housing[1]),("housing-z","Housing Z","Gehäuse Z",housing[2]),
                ("handle-x","Handle X","Griff X",handle[0]),("handle-y","Handle Y","Griff Y",handle[1]),("handle-z","Handle Z","Griff Z",handle[2]),
            ] {push_field(&mut fields,format!("process3d-play-inspector.step.chain-{id}"),if labels.is_de(){de}else{en},value);}
        }
`;
 return once(t,a,z+a);
});
for(const [path,,after] of plannedEdits){const r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,path+" "+r.stderr.toString());}
console.log("Chain crosscut catalogue, inspector, tree and readout staged across "+plannedEdits.length+" files; no production writes.");

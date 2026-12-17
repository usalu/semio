import assert from "node:assert/strict";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/",edits=[],once=(s,a,b)=>{assert.equal(s.split(a).length,2,a);return s.replace(a,b)};
async function edit(part,fn){let path=root+part,before=globalThis.wallChaserPrefix?.get(path)??await Bun.file(path).text(),after=fn(before);assert.notEqual(before,after);edits.push([path,before,after]);}
await edit("🎮️commands/🪜️step/🦀️.rs",s=>{
 s=once(s,"        let biscuit = matches!",`        let wall_chaser = matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::WallChaserTwinKerf { .. });
        if wall_chaser && payload.position.is_none() {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.wall-chaser.invalid"),ctx.labels().wall_chaser_pick.as_str().to_owned()));}
        let biscuit = matches!`);
 s=once(s,"if !biscuit && !forstner","if !wall_chaser && !biscuit && !forstner");
 const start=s.indexOf("        if biscuit {\n"),end=s.indexOf("        if forstner {\n",start);assert(start>=0&&end>start);
 let branch=s.slice(start,end).replace("if biscuit {","if wall_chaser {").replaceAll("biscuit_joiner_plan_at","wall_chaser_plan_at").replaceAll("biscuit_joiner_rule_context","wall_chaser_rule_context").replaceAll("process3d.biscuit-joiner.invalid","process3d.wall-chaser.invalid").replaceAll("biscuit_pick","wall_chaser_pick");branch=branch.replace("let plan = semio_s_artifact_process_process3d_inferences::wall_chaser_plan_at(&scene, cursor, &step.input, &step.measure)","let (measure,plan) = semio_s_artifact_process_process3d_inferences::wall_chaser_placement_at(&scene,cursor,&step.input,step.measure.clone(),payload.position.unwrap())").replace("            let mut outcomes = parameter_range_outcomes(&capability);","            step.measure=measure;\n            let mut outcomes = parameter_range_outcomes(&capability);");s=s.slice(0,start)+branch+s.slice(start);
 s=once(s,"        if copied.iter().any(|step| matches!(step.measure,ProcessMeasure::BiscuitJoinerSlot { .. }))",`        if copied.iter().any(|step| matches!(step.measure,ProcessMeasure::WallChaserTwinKerf { .. })) {return Err(ClipboardError::ParseFailed("Wall chaser cuts require a new panel datum".into()));}
        if copied.iter().any(|step| matches!(step.measure,ProcessMeasure::BiscuitJoinerSlot { .. }))`);
 return once(s," | ProcessMeasure::AngleGrinderParting { .. } => None,"," | ProcessMeasure::AngleGrinderParting { .. } | ProcessMeasure::WallChaserTwinKerf { .. } => None,");
});
await edit("🗣️terminology/🦀️.rs",s=>{
 s=once(s,"        biscuit_slot:",`        wall_chaser: native_en "Twin Kerf Wall Chaser", native_de "Mauernutfräse mit zwei Schnitten", reuse_en "Twin Kerf Wall Chaser", reuse_de "Mauernutfräse mit zwei Schnitten";
        wall_chaser_pick: native_en "Choose an unobstructed concrete top-face datum.", native_de "Einen freien Bezugspunkt auf der Betonoberseite wählen.", reuse_en "Choose an unobstructed concrete top-face datum.", reuse_de "Einen freien Bezugspunkt auf der Betonoberseite wählen.";
        biscuit_slot:`);
 s=once(s,'        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::BiscuitJoinerSlot { .. } => "', '        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::WallChaserTwinKerf { .. } => "scissors",\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::BiscuitJoinerSlot { .. } => "');
 return once(s,'        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::BiscuitJoinerSlot { .. } => labels.biscuit_slot,','        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::WallChaserTwinKerf { .. } => labels.wall_chaser,\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::BiscuitJoinerSlot { .. } => labels.biscuit_slot,');
});
await edit("🧰️kit/🦀️.rs",s=>once(s,'            ("process3d.biscuit-joiner.invalid",','            ("process3d.wall-chaser.invalid", LocalizedLabel::native("Choose an unobstructed concrete top-face datum.", "Einen freien Bezugspunkt auf der Betonoberseite wählen.")),\n            ("process3d.biscuit-joiner.invalid",'));
for(const [p,,a] of edits){let r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(a),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,p+" "+r.stderr.toString())}
assert(!Bun.argv.includes("--apply"));export const plannedEdits=edits;console.log("Wall chaser direct command and localized failure staged; retained interaction and ghost pending.");

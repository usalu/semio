import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const edits=[];
const once=(text,old,next)=>{assert.equal(text.split(old).length,2,old);return text.replace(old,next);};
async function edit(file,transform){
    const path=root+file,before=await readFile(path,"utf8");
    edits.push([path,before,transform(before)]);
}
const operation='ProcessMeasure::ForstnerBore { .. }';
const pickMessage='Choose an unobstructed position on the timber top face.';
const pickGerman='Eine freie Position auf der Holzoberseite wählen.';
await edit("🎮️commands/🪜️step/🦀️.rs",s=>{
    const a='        let twist = matches!(&capability.recipe,';
    s=once(s,a,'        let forstner = matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::ForstnerBore { .. });\n        if forstner && payload.position.is_none() {\n            return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.forstner-bore.invalid"),ctx.labels().forstner_pick.as_str().to_owned()));\n        }\n'+a);
    s=once(s,'        if !twist && !dado', '        if !forstner && !twist && !dado');
    const start=s.indexOf('        if twist {\n'),end=s.indexOf('        if matches!(step.measure, ProcessMeasure::AnnularDrill',start);
    assert(start>=0&&end>start);
    const branch=s.slice(start,end)
        .replace("if twist {","if forstner {")
        .replace("::twist_drill_plan_at", "::forstner_bore_plan_at")
        .replace(".map_err(|error| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(\"process3d.twist-drill.invalid\"), error.to_string()))?",".map_err(|_| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(\"process3d.forstner-bore.invalid\"), ctx.labels().forstner_pick.as_str().to_owned()))?")
        .replace("&plan.validation_context()","&semio_s_artifact_process_process3d_inferences::forstner_bore_rule_context(&plan)");
    s=s.slice(0,start)+branch+s.slice(start);
    s=once(s," | ProcessMeasure::PalletizeLayer { .. } => None,"," | "+operation+" | ProcessMeasure::PalletizeLayer { .. } => None,");
    const paste='        if copied.iter().any(|step| matches!(step.measure,ProcessMeasure::DiamondPowerCrosscut { .. }))';
    return once(s,paste,'        if copied.iter().any(|step| matches!(step.measure,'+operation+')) {return Err(ClipboardError::ParseFailed("Forstner bores require a new top-face entry".into()));}\n'+paste);
});
await edit("🗣️terminology/🦀️.rs",s=>{
    s=once(s,"        diamond_power: native_en","        forstner_bore: native_en \"Forstner Bore\", native_de \"Forstnerbohrung\", reuse_en \"Forstner Bore\", reuse_de \"Forstnerbohrung\";\n        forstner_pick: native_en \""+pickMessage+"\", native_de \""+pickGerman+"\", reuse_en \""+pickMessage+"\", reuse_de \""+pickGerman+"\";\n        diamond_power: native_en");
    s=once(s,'        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::DiamondPowerCrosscut { .. } => "scissors",','        semio_s_artifact_process_process3d_model::snapshot::'+operation+' => "circle-dot",\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::DiamondPowerCrosscut { .. } => "scissors",');
    return once(s,'        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::DiamondPowerCrosscut { .. } => labels.diamond_power,','        semio_s_artifact_process_process3d_model::snapshot::'+operation+' => labels.forstner_bore,\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::DiamondPowerCrosscut { .. } => labels.diamond_power,');
});
await edit("🧰️kit/🦀️.rs",s=>once(s,
    '            ("process3d.diamond-power.supports-required",',
    '            ("process3d.forstner-bore.invalid", LocalizedLabel::native("'+pickMessage+'", "'+pickGerman+'")),\n            ("process3d.diamond-power.supports-required",'));
await edit("📌️panels/🗿️artifact/🦀️.rs",s=>{
    s=once(s,"            ProcessMeasure::TwistDrill { .. } => TreeMeasureKind::TwistDrill,","            "+operation+" => TreeMeasureKind::ForstnerBore,\n            ProcessMeasure::TwistDrill { .. } => TreeMeasureKind::TwistDrill,");
    return once(s,"        TreeMeasureKind::TwistDrill => \"circle-dot\",","        TreeMeasureKind::ForstnerBore => \"circle-dot\",\n        TreeMeasureKind::TwistDrill => \"circle-dot\",");
});
await edit("🎮️commands/🔎️inspector/🦀️.rs",s=>{
    assert.equal(s.split(" | ProcessMeasure::DiamondPowerCrosscut { .. }").length,4);
    return s.replaceAll(" | ProcessMeasure::DiamondPowerCrosscut { .. }"," | "+operation+" | ProcessMeasure::DiamondPowerCrosscut { .. }");
});
await edit("🧪️tests/🪧️pane-smoke-target/🪜️composition/🦀️.rs",s=>once(s," | ProcessMeasure::DiamondPowerCrosscut { .. }"," | "+operation+" | ProcessMeasure::DiamondPowerCrosscut { .. }"));
await edit("📌️panels/🔍️inspection/🦀️.rs",s=>once(s,"        ProcessMeasure::DiamondPowerCrosscut {radius,kerf,exposure,max_depth,station,feed,supports,..} => {","        ProcessMeasure::ForstnerBore {radius,flat_depth,spur_radius,spur_depth,clearance,quill_travel,projection,chuck_radius,chuck_height,edge_web,bottom_web,entry} => {\n            for (id,en,de,value) in [\n                (\"radius\",\"Rim radius\",\"Schneidenradius\",*radius),\n                (\"flat-depth\",\"Flat depth\",\"Flachbohrtiefe\",*flat_depth),\n                (\"spur-radius\",\"Spur radius\",\"Zentrierspitzenradius\",*spur_radius),\n                (\"spur-depth\",\"Spur depth\",\"Zentrierspitzentiefe\",*spur_depth),\n                (\"clearance\",\"Approach clearance\",\"Anfahrabstand\",*clearance),\n                (\"travel\",\"Quill travel\",\"Pinolenhub\",*quill_travel),\n                (\"projection\",\"Bit projection\",\"Bohrerüberstand\",*projection),\n                (\"chuck-radius\",\"Chuck radius\",\"Bohrfutterradius\",*chuck_radius),\n                (\"chuck-height\",\"Chuck height\",\"Bohrfutterhöhe\",*chuck_height),\n                (\"edge-web\",\"Edge web\",\"Randsteg\",*edge_web),\n                (\"bottom-web\",\"Bottom web\",\"Grundsteg\",*bottom_web),\n                (\"entry-x\",\"Entry X\",\"Eintritt X\",entry[0]),\n                (\"entry-y\",\"Entry Y\",\"Eintritt Y\",entry[1]),\n                (\"entry-z\",\"Entry Z\",\"Eintritt Z\",entry[2]),\n            ] {\n                push_field(&mut fields,format!(\"process3d-play-inspector.step.forstner-{id}\"),if labels.is_de(){de}else{en},value);\n            }\n        }\n"+"        ProcessMeasure::DiamondPowerCrosscut {radius,kerf,exposure,max_depth,station,feed,supports,..} => {"));
const fmt="/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt";
for(const [p,,value] of edits){
    const r=Bun.spawnSync([fmt,"--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe"});
    assert.equal(r.exitCode,0,p+" "+r.stderr.toString());
}
export const plannedEdits=edits;
console.log("Staged Forstner direct input, localized notices, no-pose handling and tree presentation across "+edits.length+" files.");

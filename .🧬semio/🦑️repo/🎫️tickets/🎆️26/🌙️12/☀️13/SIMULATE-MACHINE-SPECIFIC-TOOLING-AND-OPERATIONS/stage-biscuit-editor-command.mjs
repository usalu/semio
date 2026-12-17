import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/", edits=[];
const once=(text,old,next)=>{assert.equal(text.split(old).length,2,old);return text.replace(old,()=>next);};
async function edit(file,transform){
    const path=root+file,before=await readFile(path,"utf8");
    edits.push([path,before,transform(before)]);
}
const operation='ProcessMeasure::BiscuitJoinerSlot { .. }', pickEn='Choose the timber edge at the blade height.', pickDe='Die Holzkante auf Blatthöhe wählen.';
await edit("🎮️commands/🪜️step/🦀️.rs",s=>{
    const a='        let forstner = matches!(&capability.recipe,',b='        let twist = matches!(&capability.recipe,';
    const start=s.indexOf(a),end=s.indexOf(b,start);
    assert(start>=0&&end>start);
    const clone=fragment=>fragment.replaceAll("ForstnerBore","BiscuitJoinerSlot").replaceAll("forstner_bore_","biscuit_joiner_").replaceAll("forstner-bore","biscuit-joiner").replaceAll("forstner_pick","biscuit_pick").replaceAll("forstner","biscuit");
    const forstnerLineEnd=s.indexOf("\n        }",start)+10;
    assert(forstnerLineEnd>start&&forstnerLineEnd<=end);
    s=s.slice(0,start)+clone(s.slice(start,forstnerLineEnd))+"\n"+s.slice(start);
    s=once(s,"        if !forstner && !twist","        if !biscuit && !forstner && !twist");
    const i=s.indexOf("        if forstner {\n"),j=s.indexOf("        if twist {\n",i);
    assert(i>=0&&j>i);
    s=s.slice(0,i)+clone(s.slice(i,j))+s.slice(i);
    s=once(s," | ProcessMeasure::ForstnerBore { .. } | ProcessMeasure::PalletizeLayer { .. } | ProcessMeasure::AngleGrinderParting { .. } => None,"," | "+operation+" | ProcessMeasure::ForstnerBore { .. } | ProcessMeasure::PalletizeLayer { .. } | ProcessMeasure::AngleGrinderParting { .. } => None,");
    const paste="        if copied.iter().any(|step| matches!(step.measure,ProcessMeasure::ForstnerBore { .. }))";
    return once(s,paste,'        if copied.iter().any(|step| matches!(step.measure,'+operation+')) {return Err(ClipboardError::ParseFailed("Biscuit slots require a new edge datum".into()));}\n'+paste);
});
await edit("🗣️terminology/🦀️.rs",s=>{
    s=once(s,"        forstner_bore: native_en","        biscuit_slot: native_en \"Biscuit Slot\", native_de \"Flachdübelnut\", reuse_en \"Biscuit Slot\", reuse_de \"Flachdübelnut\";\n        biscuit_pick: native_en \""+pickEn+"\", native_de \""+pickDe+"\", reuse_en \""+pickEn+"\", reuse_de \""+pickDe+"\";\n        forstner_bore: native_en");
    s=once(s,'        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ForstnerBore { .. } => "circle-dot",','        semio_s_artifact_process_process3d_model::snapshot::'+operation+' => "scissors",\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ForstnerBore { .. } => "circle-dot",');
    return once(s,'        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ForstnerBore { .. } => labels.forstner_bore,','        semio_s_artifact_process_process3d_model::snapshot::'+operation+' => labels.biscuit_slot,\n        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::ForstnerBore { .. } => labels.forstner_bore,');
});
await edit("🧰️kit/🦀️.rs",s=>once(s,
    '            ("process3d.forstner-bore.invalid",',
    '            ("process3d.biscuit-joiner.invalid", LocalizedLabel::native("'+pickEn+'", "'+pickDe+'")),\n            ("process3d.forstner-bore.invalid",'));
await edit("📌️panels/🗿️artifact/🦀️.rs",s=>{
    s=once(s,"            ProcessMeasure::ForstnerBore { .. } => TreeMeasureKind::ForstnerBore,","            "+operation+" => TreeMeasureKind::BiscuitJoinerSlot,\n            ProcessMeasure::ForstnerBore { .. } => TreeMeasureKind::ForstnerBore,");
    return once(s,"        TreeMeasureKind::ForstnerBore => \"circle-dot\",","        TreeMeasureKind::BiscuitJoinerSlot => \"scissors\",\n        TreeMeasureKind::ForstnerBore => \"circle-dot\",");
});
await edit("🎮️commands/🔎️inspector/🦀️.rs",s=>{
    assert.equal(s.split(" | ProcessMeasure::ForstnerBore { .. }").length,4);
    return s.replaceAll(" | ProcessMeasure::ForstnerBore { .. }"," | "+operation+" | ProcessMeasure::ForstnerBore { .. }");
});
await edit("🧪️tests/🪧️pane-smoke-target/🪜️composition/🦀️.rs",s=>once(s," | ProcessMeasure::ForstnerBore { .. }"," | "+operation+" | ProcessMeasure::ForstnerBore { .. }"));
await edit("📌️panels/🔍️inspection/🦀️.rs",s=>once(s,"        ProcessMeasure::ForstnerBore {radius,flat_depth,spur_radius,spur_depth,clearance,quill_travel,projection,chuck_radius,chuck_height,edge_web,bottom_web,entry} => {","        ProcessMeasure::BiscuitJoinerSlot {radius,thickness,depth,travel,approach,edge_web,bottom_web,datum,..} => {\n            for (id,en,de,value) in [\n                (\"radius\",\"Blade radius\",\"Blattradius\",*radius),\n                (\"thickness\",\"Blade thickness\",\"Blattdicke\",*thickness),\n                (\"depth\",\"Plunge depth\",\"Eintauchtiefe\",*depth),\n                (\"travel\",\"Available stroke\",\"Verfügbarer Hub\",*travel),\n                (\"approach\",\"Approach clearance\",\"Anfahrabstand\",*approach),\n                (\"edge-web\",\"End web\",\"Randsteg\",*edge_web),\n                (\"face-web\",\"Remaining face web\",\"Reststeg an der Fläche\",*bottom_web),\n                (\"datum-x\",\"Edge datum X\",\"Kantenbezug X\",datum[0]),\n                (\"datum-y\",\"Edge datum Y\",\"Kantenbezug Y\",datum[1]),\n                (\"datum-z\",\"Edge datum Z\",\"Kantenbezug Z\",datum[2]),\n            ] {\n                push_field(&mut fields,format!(\"process3d-play-inspector.step.biscuit-{id}\"),if labels.is_de(){de}else{en},value);\n            }\n        }\n"+"        ProcessMeasure::ForstnerBore {radius,flat_depth,spur_radius,spur_depth,clearance,quill_travel,projection,chuck_radius,chuck_height,edge_web,bottom_web,entry} => {"));
const fmt="/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt";
for(const [p,,value] of edits){
    const r=Bun.spawnSync([fmt,"--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe"});
    assert.equal(r.exitCode,0,p+" "+r.stderr.toString());
}
export const plannedEdits=edits;
console.log("Staged Biscuit Joiner direct input, localized notices, no-pose handling and tree presentation across "+edits.length+" files.");

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/", workpiece="🎭️modes/✏️edit/🪟️windows/🪚️workpiece/";
const edits=[];
const once=(text,old,next)=>{assert.equal(text.split(old).length,2,old);return text.replace(old,()=>next);};
async function edit(file,transform){
    const path=root+file,before=await readFile(path,"utf8");
    edits.push([path,before,transform(before)]);
}
const operation='ProcessMeasure::BiscuitJoinerSlot { .. }',recipe='MeasureRecipe::BiscuitJoinerSlot { .. }';
const pickMessage='Choose the timber edge at the blade height.';
const pickGerman='Die Holzkante auf Blatthöhe wählen.';
const ghost=await readFile(import.meta.dir+"/biscuit-editor-ghost.rs","utf8");
await edit(workpiece+"👆️placement/🦀️.rs",s=>{
    s=s.replaceAll(" | ProcessMeasure::ForstnerBore { .. }"," | "+operation+" | ProcessMeasure::ForstnerBore { .. }");
    s=s.replaceAll(" | MeasureRecipe::ForstnerBore { .. }"," | "+recipe+" | MeasureRecipe::ForstnerBore { .. }");
    s=once(s,"        ProcessMeasure::ForstnerBore { radius,flat_depth", "        ProcessMeasure::BiscuitJoinerSlot { radius,thickness,depth,.. } => (*radius > *depth).then_some([*radius,*thickness,*depth]),\n        ProcessMeasure::ForstnerBore { radius,flat_depth");
    return once(s,"/// 💠 Shows the Forstner rim",ghost+"\n/// 💠 Shows the Forstner rim");
});
await edit(workpiece+"🦀️.rs",s=>{
    const start=s.indexOf("    let forstner_ghost ="),end=s.indexOf("    let twist_ghost =",start);
    assert(start>=0&&end>start);
    const branch=s.slice(start,end)
        .replace("let forstner_ghost","let biscuit_ghost")
        .replace("ProcessMeasure::ForstnerBore","ProcessMeasure::BiscuitJoinerSlot")
        .replace("forstner_bore_plan_at","biscuit_joiner_plan_at")
        .replace("forstner_bore_rule_context","biscuit_joiner_rule_context")
        .replace("placement::forstner_bore_ghost_json","placement::biscuit_joiner_ghost_json")
        .replace('rule_id:"forstner-bore-clearance"','rule_id:"biscuit-joiner-clearance"')
        .replace("Choose an unobstructed position on the timber top face.",pickMessage)
        .replace("Eine freie Position auf der Holzoberseite wählen.",pickGerman);
    s=s.slice(0,start)+branch+s.slice(start);
    return once(s,".or(forstner_ghost).or(twist_ghost)",".or(biscuit_ghost).or(forstner_ghost).or(twist_ghost)");
});
await edit("🎮️commands/🌍️world/🦀️.rs",s=>{
    s=once(s," | ProcessMeasure::ForstnerBore { .. } | ProcessMeasure::TwistDrill", " | "+operation+" | ProcessMeasure::ForstnerBore { .. } | ProcessMeasure::TwistDrill");
    const a="            if matches!(step.measure, ProcessMeasure::ForstnerBore { .. }) {",end=s.indexOf("            if matches!(step.measure, ProcessMeasure::TwistDrill",s.indexOf(a));
    const b=s.slice(s.indexOf(a),end).replace("ProcessMeasure::ForstnerBore","ProcessMeasure::BiscuitJoinerSlot").replaceAll("forstner_bore_","biscuit_joiner_");
    return once(s,a,b+a);
});
await edit("📌️panels/🛍️catalogue/🦀️.rs",s=>{
    s=once(s,"    let geometry_checked = grinder || forstner", "    let biscuit = matches!(&capability.recipe,"+recipe+");\n    let geometry_checked = biscuit || grinder || forstner");
    const a="    if forstner { summary =";
    return once(s,a,'    if biscuit { summary = format!("{} · {summary}",if labels.is_de(){"'+pickGerman+'"}else{"'+pickMessage+'"}); }\n'+a);
});
await edit("📌️panels/👁️preview/🦀️.rs",s=>once(s,
    "        ProcessMeasure::ForstnerBore { radius,flat_depth,spur_depth,.. }",
    '        ProcessMeasure::BiscuitJoinerSlot { radius,thickness,depth,.. } => format!("Ø {} mm · {} mm · {} {} mm",millimetres(2.0*radius),millimetres(*thickness),labels.field_depth.as_str(),millimetres(*depth)),\n        ProcessMeasure::ForstnerBore { radius,flat_depth,spur_depth,.. }'));
const fmt="/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt";
for(const [p,,value] of edits){
    const r=Bun.spawnSync([fmt,"--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe"});
    assert.equal(r.exitCode,0,p+" "+r.stderr.toString());
}
export const plannedEdits=edits;
console.log("Staged Biscuit Joiner selected-member preview, pointer validation, and readout across "+edits.length+" files.");

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/", workpiece="🎭️modes/✏️edit/🪟️windows/🪚️workpiece/";
const edits=[];
const once=(text,old,next)=>{assert.equal(text.split(old).length,2,old);return text.replace(old,next);};
async function edit(file,transform){
    const path=root+file,before=await readFile(path,"utf8");
    edits.push([path,before,transform(before)]);
}
const operation='ProcessMeasure::ForstnerBore { .. }';
const recipe='MeasureRecipe::ForstnerBore { .. }';
const pickMessage='Choose an unobstructed position on the timber top face.';
const pickGerman='Eine freie Position auf der Holzoberseite wählen.';
const ghost=await readFile(import.meta.dir+"/forstner-press-editor-ghost.rs","utf8");
await edit(workpiece+"👆️placement/🦀️.rs",s=>{
    s=s.replaceAll(" | ProcessMeasure::TwistDrill { .. }"," | "+operation+" | ProcessMeasure::TwistDrill { .. }");
    s=s.replaceAll(" | MeasureRecipe::TwistDrill { .. }"," | "+recipe+" | MeasureRecipe::TwistDrill { .. }");
    s=once(s,"        ProcessMeasure::TwistDrill { radius, point_angle","        ProcessMeasure::ForstnerBore { radius,flat_depth,spur_radius,spur_depth,.. } => (*radius > *spur_radius && *spur_radius > 0.0).then_some([*radius,*flat_depth,*spur_depth]),\n        ProcessMeasure::TwistDrill { radius, point_angle");
    return once(s,"/// 🌀️ Shows the full-diameter shaft",ghost+"\n/// 🌀️ Shows the full-diameter shaft");
});
await edit(workpiece+"🦀️.rs",s=>{
    const start=s.indexOf("    let twist_ghost ="),end=s.indexOf("    let annular_ghost =",start);
    assert(start>=0&&end>start);
    const branch=s.slice(start,end)
        .replace("let twist_ghost","let forstner_ghost")
        .replace("ProcessMeasure::TwistDrill", "ProcessMeasure::ForstnerBore")
        .replace("twist_drill_plan_at", "forstner_bore_plan_at")
        .replace("&plan.validation_context()","&semio_s_artifact_process_process3d_inferences::forstner_bore_rule_context(&plan)")
        .replace("placement::twist_drill_ghost_json","placement::forstner_bore_ghost_json")
        .replace('rule_id:"twist-drill-feed"','rule_id:"forstner-bore-clearance"')
        .replace("Choose a clear position on a suitable top face within the drill stroke.",pickMessage)
        .replace("Eine freie Position auf einer geeigneten Oberseite innerhalb des Bohrhubs wählen.",pickGerman);
    s=s.slice(0,start)+branch+s.slice(start);
    return once(s,".or(twist_ghost).or(rip_ghost)",".or(forstner_ghost).or(twist_ghost).or(rip_ghost)");
});
await edit("🎮️commands/🌍️world/🦀️.rs",s=>{
    s=once(s," | ProcessMeasure::TwistDrill { .. } | ProcessMeasure::DadoCut", " | "+operation+" | ProcessMeasure::TwistDrill { .. } | ProcessMeasure::DadoCut");
    const a="            if matches!(step.measure, ProcessMeasure::TwistDrill { .. }) {";
    const end=s.indexOf("            let result =",s.indexOf(a));
    const b=s.slice(s.indexOf(a),end)
        .replace("ProcessMeasure::TwistDrill","ProcessMeasure::ForstnerBore")
        .replaceAll("twist_drill_plan_at","forstner_bore_plan_at")
        .replace("find_capability, forstner_bore_plan_at","find_capability, forstner_bore_plan_at, forstner_bore_rule_context, parameter_range_outcomes")
        .replace("return (!blocks(&evaluate_capability(capability, &plan.validation_context()))).then_some(step);","let mut outcomes = parameter_range_outcomes(capability);\n                outcomes.extend(evaluate_capability(capability,&forstner_bore_rule_context(&plan)));\n                return (!blocks(&outcomes)).then_some(step);");
    return once(s,a,b+a);
});
await edit("📌️panels/🛍️catalogue/🦀️.rs",s=>{
    s=once(s,"    let geometry_checked = palletizer || diamond_power", "    let forstner = matches!(&capability.recipe,"+recipe+");\n    let geometry_checked = forstner || palletizer || diamond_power");
    const a='    if twist_drill { summary =';
    return once(s,a,'    if forstner { summary = format!("{} · {summary}",if labels.is_de(){"'+pickGerman+'"}else{"'+pickMessage+'"}); }\n'+a);
});
await edit("📌️panels/👁️preview/🦀️.rs",s=>once(s,
    "        ProcessMeasure::TwistDrill { radius,point_angle,stroke,.. }",
    '        ProcessMeasure::ForstnerBore { radius,flat_depth,spur_depth,.. } => format!("Ø {} mm · {} {} mm · {} {} mm",millimetres(2.0*radius),labels.field_depth.as_str(),millimetres(*flat_depth),if labels.is_de(){"Zentrierspitze"}else{"Center spur"},millimetres(*spur_depth)),\n        ProcessMeasure::TwistDrill { radius,point_angle,stroke,.. }'));
const fmt="/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt";
for(const [p,,value] of edits){
    const r=Bun.spawnSync([fmt,"--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe"});
    assert.equal(r.exitCode,0,p+" "+r.stderr.toString());
}
export const plannedEdits=edits;
console.log("Staged Forstner selected-member preview, pointer validation and readout across "+edits.length+" files.");

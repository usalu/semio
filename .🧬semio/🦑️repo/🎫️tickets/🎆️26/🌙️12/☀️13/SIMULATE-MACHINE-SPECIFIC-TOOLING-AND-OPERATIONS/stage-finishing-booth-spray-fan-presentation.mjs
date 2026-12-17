import assert from "node:assert/strict";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const prefix=globalThis.finishingSprayEditorPrefix??new Map();
const plannedEdits=[];
const once=(text,old,next)=>{assert(old);assert.equal(text.split(old).length,2,old);return text.replace(old,()=>next);};
async function edit(part,fn) {
    const path=root+part,before=prefix.get(path)??await Bun.file(path).text(),after=fn(before);
    assert.notEqual(after,before);
    plannedEdits.push([path,before,after]);
}
await edit("🗣️terminology/🦀️.rs",s=>{
    s=once(s,"        wet_cure:",`        finishing_spray: native_en "Spray Finish", native_de "Sprühen", reuse_en "Spray Finish", reuse_de "Sprühen";
        wet_cure:`);
    const scope="        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::";
    for(const result of ['"layers"',"labels.wet_cure"]) {
        const a=scope+"WetCure { .. } => "+result+",";
        s=once(s,a,a.replace("WetCure { .. }","FinishingBoothSprayFan { .. }").replace("labels.wet_cure","labels.finishing_spray")+"\n"+a);
    }
    return s;
});
await edit("📌️panels/🗿️artifact/🦀️.rs",s=>{
    for(const a of ["            ProcessMeasure::WetCure { .. } => TreeMeasureKind::WetCure,", '        TreeMeasureKind::WetCure => "layers",'])
        s=once(s,a,a.replaceAll("WetCure","FinishingBoothSprayFan")+"\n"+a);
    return s;
});
await edit("📌️panels/👁️preview/🦀️.rs",s=>{
    const a="        ProcessMeasure::WetCure { duration_seconds, blanket_width, blanket_depth, .. } =>";
    return once(s,a,`        ProcessMeasure::FinishingBoothSprayFan{width,depth,..}=>format!("{} × {} mm",millimetres(*width),millimetres(*depth)),
`+a);
});
await edit("📌️panels/🔍️inspection/🦀️.rs",s=>{
    const a="        ProcessMeasure::WetCure { duration_seconds, blanket_width, blanket_depth, pose } => {";
    return once(s,a,`        ProcessMeasure::FinishingBoothSprayFan {width,depth,film,recoat_time,seconds_since_prior_coat,surface_grit,ventilated,mask_confirmed,surface_clean,..} => {
            for (id,en,de,value) in [("width","Width (m)","Breite (m)",*width),("depth","Depth (m)","Tiefe (m)",*depth),("film","Nominal film (µm)","Nennschicht (µm)",*film*1e6),("recoat","Recoat interval (min)","Überarbeitungsintervall (min)",*recoat_time/60.),("elapsed","Time since prior coat (min)","Zeit seit der letzten Schicht (min)",*seconds_since_prior_coat/60.),("grit","Surface grit","Schliffkörnung",*surface_grit)] {
                push_field(&mut fields,format!("process3d-play-inspector.step.spray-{id}"),if labels.is_de(){de}else{en},value);
            }
            for (id,en,de,value) in [("ventilation","Ventilated booth","Belüftete Kabine",*ventilated),("mask","Masking in place","Abdeckung angebracht",*mask_confirmed),("clean","Clean surface","Saubere Oberfläche",*surface_clean)] {
                let value=if labels.is_de(){if value{"Ja"}else{"Nein"}}else if value{"Yes"}else{"No"};
                push_field(&mut fields,format!("process3d-play-inspector.step.spray-{id}"),if labels.is_de(){de}else{en},value);
            }
        }
`+a);
});
await edit("📌️panels/🛍️catalogue/🦀️.rs",s=>{
    const marker=s.split("\n").find(x=>x.includes("let grinder = matches!"));
    s=once(s,marker,marker+"\n    let finishing_spray = matches!(&capability.recipe,MeasureRecipe::FinishingBoothSprayFan { .. });");
    s=once(s,"let geometry_checked = ","let geometry_checked = finishing_spray || ");
    const note=s.split("\n").find(x=>x.trimStart().startsWith("if grinder { summary"));
    return once(s,note,note+`\n    if finishing_spray { summary=format!("{} · {summary}",if labels.is_de(){"Auflage, Abdeckung, saubere Oberfläche und Belüftung bestätigen"}else{"Confirm support, masking, clean surface and ventilation"}); }`);
});
const fmt=process.env.SEMIO_PLACEMENT_RUSTFMT??Bun.which("rustfmt");
assert(fmt);
for(const [path,,after] of plannedEdits) {
    const result=Bun.spawnSync([fmt,"--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});
    assert.equal(result.exitCode,0,path+" "+result.stderr.toString());
}
export {plannedEdits};

import assert from "node:assert/strict";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const prefix=globalThis.finishingOilPrefix??new Map();
const plannedEdits=[];
const once=(text,old,next)=>{assert(old);assert.equal(text.split(old).length,2,old);return text.replace(old,()=>next);};
async function edit(part,fn) {
    const path=root+part,before=prefix.get(path)??await Bun.file(path).text(),after=fn(before);
    assert.notEqual(after,before);
    plannedEdits.push([path,before,after]);
}
await edit("🗣️terminology/🦀️.rs",s=>{
    s=once(s,"        wet_cure:",`        finishing_oil: native_en "Oil Finish", native_de "Ölen", reuse_en "Oil Finish", reuse_de "Ölen";
        wet_cure:`);
    const scope="        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::";
    for(const result of ['"layers"',"labels.wet_cure"]) {
        const a=scope+"WetCure { .. } => "+result+",";
        s=once(s,a,a.replace("WetCure { .. }","FinishingBoothOilWipe { .. }").replace("labels.wet_cure","labels.finishing_oil")+"\n"+a);
    }
    return s;
});
await edit("📌️panels/🗿️artifact/🦀️.rs",s=>{
    for(const a of ["            ProcessMeasure::WetCure { .. } => TreeMeasureKind::WetCure,", '        TreeMeasureKind::WetCure => "layers",'])
        s=once(s,a,a.replaceAll("WetCure","FinishingBoothOilWipe")+"\n"+a);
    return s;
});
await edit("📌️panels/👁️preview/🦀️.rs",s=>{
    const a="        ProcessMeasure::WetCure { duration_seconds, blanket_width, blanket_depth, .. } =>";
    return once(s,a,`        ProcessMeasure::FinishingBoothOilWipe{width,depth,..}=>format!("{} × {} mm",millimetres(*width),millimetres(*depth)),
`+a);
});
await edit("📌️panels/🔍️inspection/🦀️.rs",s=>{
    const a="        ProcessMeasure::WetCure { duration_seconds, blanket_width, blanket_depth, pose } => {";
    return once(s,a,`        ProcessMeasure::FinishingBoothOilWipe {width,depth,film,wipe_time,cure_time,surface_grit,dry,dust_free,ventilation,..} => {
            for (id,en,de,value) in [("width","Width (m)","Breite (m)",*width),("depth","Depth (m)","Tiefe (m)",*depth),("film","Wet oil film (µm)","Nassölfilm (µm)",*film*1e6),("wipe","Wipe-off interval (min)","Abwischintervall (min)",*wipe_time/60.),("cure","Cure interval (h)","Trockenintervall (h)",*cure_time/3600.),("grit","Surface grit","Schliffkörnung",*surface_grit)] {
                push_field(&mut fields,format!("process3d-play-inspector.step.oil-{id}"),if labels.is_de(){de}else{en},value);
            }
            for (id,en,de,value) in [("dry","Timber is dry","Holz ist trocken",*dry),("dust","Dust-free surface","Staubfreie Oberfläche",*dust_free),("ventilation","Ventilated booth","Belüftete Kabine",*ventilation)] {
                let value=if labels.is_de(){if value{"Ja"}else{"Nein"}}else if value{"Yes"}else{"No"};
                push_field(&mut fields,format!("process3d-play-inspector.step.oil-{id}"),if labels.is_de(){de}else{en},value);
            }
        }
`+a);
});
await edit("📌️panels/🛍️catalogue/🦀️.rs",s=>{
    const marker=s.split("\n").find(x=>x.includes("let grinder = matches!"));
    s=once(s,marker,marker+"\n    let finishing_oil = matches!(&capability.recipe,MeasureRecipe::FinishingBoothOilWipe { .. });");
    s=once(s,"let geometry_checked = ","let geometry_checked = finishing_oil || ");
    const note=s.split("\n").find(x=>x.trimStart().startsWith("if grinder { summary"));
    return once(s,note,note+`\n    if finishing_oil { summary=format!("{} · {summary}",if labels.is_de(){"Auflage, trockenes Holz, staubfreie Oberfläche und Belüftung bestätigen"}else{"Confirm support, dry timber, dust-free surface and ventilation"}); }`);
});
const fmt=process.env.SEMIO_PLACEMENT_RUSTFMT??Bun.which("rustfmt");
assert(fmt);
for(const [path,,after] of plannedEdits) {
    const result=Bun.spawnSync([fmt,"--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});
    assert.equal(result.exitCode,0,path+" "+result.stderr.toString());
}
export {plannedEdits};

import assert from "node:assert/strict";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const prefix=globalThis.surfaceGrindPrefix??new Map();
const plannedEdits=[];
const once=(text,old,next)=>{assert(old);assert.equal(text.split(old).length,2,old);return text.replace(old,()=>next);};
async function edit(part,fn) {
    const path=root+part,before=prefix.get(path)??await Bun.file(path).text(),after=fn(before);
    assert.notEqual(after,before);
    plannedEdits.push([path,before,after]);
}
await edit("🗣️terminology/🦀️.rs",s=>{
    s=once(s,"        wet_cure:",`        surface_grind: native_en "Surface Grinding", native_de "Betonschleifen", reuse_en "Surface Grinding", reuse_de "Betonschleifen";
        wet_cure:`);
    const scope="        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::";
    for(const result of ['"layers"',"labels.wet_cure"]) {
        const a=scope+"WetCure { .. } => "+result+",";
        s=once(s,a,a.replace("WetCure { .. }","ConcreteSurfaceGrind { .. }").replace("labels.wet_cure","labels.surface_grind")+"\n"+a);
    }
    return s;
});
await edit("📌️panels/🗿️artifact/🦀️.rs",s=>{
    for(const a of ["            ProcessMeasure::WetCure { .. } => TreeMeasureKind::WetCure,", '        TreeMeasureKind::WetCure => "layers",'])
        s=once(s,a,a.replaceAll("WetCure","ConcreteSurfaceGrind")+"\n"+a);
    return s;
});
await edit("📌️panels/👁️preview/🦀️.rs",s=>{
    const a="        ProcessMeasure::WetCure { duration_seconds, blanket_width, blanket_depth, .. } =>";
    return once(s,a,`        ProcessMeasure::ConcreteSurfaceGrind{pad_diameter,grind_depth,..}=>format!("{} × {} mm",millimetres(*pad_diameter),millimetres(*grind_depth)),
`+a);
});
await edit("📌️panels/🔍️inspection/🦀️.rs",s=>{
    const a="        ProcessMeasure::WetCure { duration_seconds, blanket_width, blanket_depth, pose } => {";
    return once(s,a,`        ProcessMeasure::ConcreteSurfaceGrind {pad_diameter,grind_depth,max_pass_depth,start,end,supported,extraction_confirmed,..} => {
            for (id,en,de,value) in [("pad","Pad diameter (m)","Schleiftellerdurchmesser (m)",*pad_diameter),("depth","Modeled depth (m)","Modellierte Tiefe (m)",*grind_depth),("pass","Maximum pass depth (m)","Maximale Durchgangstiefe (m)",*max_pass_depth),("feed","Feed length (m)","Vorschublänge (m)",end[0]-start[0])] {push_field(&mut fields,format!("process3d-play-inspector.step.grind-{id}"),if labels.is_de(){de}else{en},value);}
            for(id,en,de,value) in [("support","Supported slab","Abgestützte Platte",*supported),("extraction","Extraction confirmed","Absaugung bestätigt",*extraction_confirmed)]{let value=if labels.is_de(){if value{"Ja"}else{"Nein"}}else if value{"Yes"}else{"No"};push_field(&mut fields,format!("process3d-play-inspector.step.grind-{id}"),if labels.is_de(){de}else{en},value);}
        }
`+a);
});
await edit("📌️panels/🛍️catalogue/🦀️.rs",s=>{
    const marker=s.split("\n").find(x=>x.includes("let grinder = matches!"));
    s=once(s,marker,marker+"\n    let surface_grind = matches!(&capability.recipe,MeasureRecipe::ConcreteSurfaceGrind { .. });");
    s=once(s,"let geometry_checked = ","let geometry_checked = surface_grind || ");
    const note=s.split("\n").find(x=>x.trimStart().startsWith("if grinder { summary"));
    return once(s,note,note+`\n    if surface_grind { summary=format!("{} · {summary}",if labels.is_de(){"Abstützung und Staubabsaugung bestätigen"}else{"Confirm slab support and dust extraction"}); }`);
});
const fmt=process.env.SEMIO_PLACEMENT_RUSTFMT??Bun.which("rustfmt");
assert(fmt);
for(const [path,,after] of plannedEdits) {
    const result=Bun.spawnSync([fmt,"--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});
    assert.equal(result.exitCode,0,path+" "+result.stderr.toString());
}
export {plannedEdits};

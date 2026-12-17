import assert from "node:assert/strict";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const prefix=globalThis.deburringEdgeEditorPrefix??new Map();
const plannedEdits=[];
const once=(text,old,next)=>{assert(old);assert.equal(text.split(old).length,2,old);return text.replace(old,()=>next);};
async function edit(part,fn) {
    const path=root+part,before=prefix.get(path)??await Bun.file(path).text(),after=fn(before);
    assert.notEqual(after,before);
    plannedEdits.push([path,before,after]);
}
await edit("🗣️terminology/🦀️.rs",s=>{
    s=once(s,"        wet_cure:",`        edge_chamfer: native_en "Edge Chamfer", native_de "Kantenfase", reuse_en "Edge Chamfer", reuse_de "Kantenfase";
        wet_cure:`);
    const scope="        semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::";
    for(const result of ['"layers"',"labels.wet_cure"]) {
        const a=scope+"WetCure { .. } => "+result+",";
        s=once(s,a,a.replace("WetCure { .. }","DeburringMachineEdgeChamfer { .. }").replace("labels.wet_cure","labels.edge_chamfer")+"\n"+a);
    }
    return s;
});
await edit("📌️panels/🗿️artifact/🦀️.rs",s=>{
    for(const a of ["            ProcessMeasure::WetCure { .. } => TreeMeasureKind::WetCure,", '        TreeMeasureKind::WetCure => "layers",'])
        s=once(s,a,a.replaceAll("WetCure","DeburringMachineEdgeChamfer")+"\n"+a);
    return s;
});
await edit("📌️panels/👁️preview/🦀️.rs",s=>{
    const a="        ProcessMeasure::WetCure { duration_seconds, blanket_width, blanket_depth, .. } =>";
    return once(s,a,`        ProcessMeasure::DeburringMachineEdgeChamfer{chamfer_width,chamfer_depth,..}=>format!("{} × {} mm",millimetres(*chamfer_width),millimetres(*chamfer_depth)),
`+a);
});
await edit("📌️panels/🔍️inspection/🦀️.rs",s=>{
    const a="        ProcessMeasure::WetCure { duration_seconds, blanket_width, blanket_depth, pose } => {";
    return once(s,a,`        ProcessMeasure::DeburringMachineEdgeChamfer {chamfer_width,chamfer_depth,edge_length,locked,guarded,extraction_confirmed,..} => {
            for (id,en,de,value) in [("width","Chamfer width (m)","Fasenbreite (m)",*chamfer_width),("depth","Modeled depth (m)","Modellierte Tiefe (m)",*chamfer_depth),("length","Edge length (m)","Kantenlänge (m)",*edge_length)] {push_field(&mut fields,format!("process3d-play-inspector.step.chamfer-{id}"),if labels.is_de(){de}else{en},value);}
            for(id,en,de,value) in [("support","Locked sheet","Gespannte Platte",*locked),("guard","Guard fitted","Schutz montiert",*guarded),("extraction","Extraction confirmed","Absaugung bestätigt",*extraction_confirmed)]{let value=if labels.is_de(){if value{"Ja"}else{"Nein"}}else if value{"Yes"}else{"No"};push_field(&mut fields,format!("process3d-play-inspector.step.chamfer-{id}"),if labels.is_de(){de}else{en},value);}
        }
`+a);
});
await edit("📌️panels/🛍️catalogue/🦀️.rs",s=>{
    const marker=s.split("\n").find(x=>x.includes("let grinder = matches!"));
    s=once(s,marker,marker+"\n    let edge_chamfer = matches!(&capability.recipe,MeasureRecipe::DeburringMachineEdgeChamfer { .. });");
    s=once(s,"let geometry_checked = ","let geometry_checked = edge_chamfer || ");
    const note=s.split("\n").find(x=>x.trimStart().startsWith("if grinder { summary"));
    return once(s,note,note+`\n    if edge_chamfer { summary=format!("{} · {summary}",if labels.is_de(){"Spannung, Schutz und Absaugung bestätigen"}else{"Confirm locking, guard and extraction"}); }`);
});
const fmt=process.env.SEMIO_PLACEMENT_RUSTFMT??Bun.which("rustfmt");
assert(fmt);
for(const [path,,after] of plannedEdits) {
    const result=Bun.spawnSync([fmt,"--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});
    assert.equal(result.exitCode,0,path+" "+result.stderr.toString());
}
export {plannedEdits};

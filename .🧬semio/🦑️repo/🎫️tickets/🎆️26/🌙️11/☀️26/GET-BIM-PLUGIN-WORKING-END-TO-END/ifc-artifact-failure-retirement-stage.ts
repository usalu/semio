import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated"), from=join(gen,"q6"), out=join(gen,"q8"), sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
if(existsSync(out))throw Error("candidate exists");
const desc=JSON.parse(readFileSync(join(from,"patch-stage.json"),"utf8")),patch=readFileSync(join(from,"input.patch"),"utf8");
if(sha(patch)!==desc.patchSha256)throw Error("q6 changed");
const before=new Map<string,Uint8Array>(desc.files.map((r:{path:string;pre:string})=>{const b=readFileSync(resolve(root,r.path));if(sha(b)!==r.pre)throw Error("preimage changed: "+r.path);return [r.path,b]}));
const {applyToolingPatchImagesV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
const images=applyToolingPatchImagesV1(before,patch);for(const r of desc.files)if(sha(images.get(r.path)!)!==r.post)throw Error("q6 postimage changed: "+r.path);
const base="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/", editor=base+"✏️editor/🎮️commands/📤️export-model/🦀️.rs", test=base+"✏️editor/🎮️commands/📤️export-model/🧪️tests/🔬️unit/🦀️.rs";
const once=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("anchor "+a.slice(0,120));return s.replace(a,b)};
let a=Buffer.from(images.get(editor)!).toString("utf8"),b=Buffer.from(images.get(test)!).toString("utf8");
a=once(a,`    if format == "bcf" {
        let mut output = issues_output(model, &artifact)?;
        output.ifc_artifact = Some(artifact);
        return Ok(output);
    }
    artifact_output(&stem(&model.project.name), artifact)`,`    if format == "bcf" { return issues_output(model, &artifact); }
    artifact_output(&stem(&model.project.name), artifact)`);
a=once(a,`fn artifact_output(stem: &str, artifact: IfcExportArtifact) -> Result<Output, Fault> {
    let (data, encoding) = binary(artifact.bytes());
    Ok(Output { filename: format!("{stem}.ifc"), mime_type: "application/x-step", data, encoding, ifc_artifact: Some(artifact) })
}`,`fn artifact_output_ref(stem: &str, artifact: &IfcExportArtifact) -> Output {
    let (data, encoding) = binary(artifact.bytes());
    Output { filename: format!("{stem}.ifc"), mime_type: "application/x-step", data, encoding, ifc_artifact: None }
}

fn artifact_output(stem: &str, artifact: IfcExportArtifact) -> Result<Output, Fault> {
    let mut output = artifact_output_ref(stem, &artifact);
    output.ifc_artifact = Some(artifact);
    Ok(output)
}`);
a=once(a,`            let mut output = export_artifact_output(format, snapshot, artifact.map_err(|error| failed(format, error))?)?;
            self.artifact = output.ifc_artifact.take().map(ControlledRetirement::retain);
            self.complete = true;`,`            let artifact = artifact.map_err(|error| failed(format, error))?;
            self.artifact = Some(ControlledRetirement::retain(artifact));
            let artifact = self.artifact.as_ref().and_then(|owner| owner.original()).expect("completed IFC artifact retains its owner");
            let output = if format == "bcf" { issues_output(snapshot, artifact)? } else { artifact_output_ref(&stem(&snapshot.project.name), artifact) };
            self.complete = true;`);
a=once(a,"        let writer = &mut self.writer;\n        let mut stage = \"bim-export-infer\";","        let writer = &mut self.writer;\n        let artifact = &mut self.artifact;\n        let mut stage = \"bim-export-infer\";");
a=once(a,`            advance_ifc(format, snapshot, inferred, writer).map(|progress| match progress {
                Advance::Done(output) => Some(output),
                Advance::Progress(_) => None,
            })`,`            match writer.step(snapshot, inferred) {
                None => Ok(None),
                Some(result) => {
                    let completed = result.map_err(|error| failed(format, error))?;
                    *artifact = Some(ControlledRetirement::retain(completed));
                    let completed = artifact.as_ref().and_then(|owner| owner.original()).expect("completed IFC artifact retains its owner");
                    if format == "bcf" { issues_output(snapshot, completed).map(Some) }
                    else { Ok(Some(artifact_output_ref(&stem(&snapshot.project.name), completed))) }
                }
            }`);
a=once(a,`        if let Some(mut output) = output.transpose()?.flatten() {
            self.artifact = output.ifc_artifact.take().map(ControlledRetirement::retain);
            self.complete = true;`,`        if let Some(output) = output.transpose()?.flatten() {
            self.complete = true;`);
b=once(b,`    for cancel_during_writer in [false, true] {
        let model: ModelSnapshot = semio_framework_pack_json::from_json_str(`,`    for (cancel_during_writer, missing_selection) in [(false, false), (true, false), (false, true)] {
        let mut model: ModelSnapshot = semio_framework_pack_json::from_json_str(`);
b=once(b,`        ).expect("the pinned shipped House decodes");
        let snapshot = Arc::new(model);`,`        ).expect("the pinned shipped House decodes");
        if missing_selection { model.issues.get_mut("is-1").expect("headroom issue").elements.push("missing-ifc-product".into()); }
        let snapshot = Arc::new(model);`);
b=once(b,"        let mut canceled = false;\n        for _ in 0..10_000 {","        let mut canceled = false;\n        let mut refused = false;\n        for _ in 0..10_000 {");
b=once(b,"                    assert!(!cancel_during_writer);","                    assert!(!cancel_during_writer && !missing_selection);");
b=once(b,`                Err(_) if cancel_during_writer && family_turns == 1 => { canceled = true; break; }
                _ => panic!("unexpected mounted BCF state"),`,`                Err(_) if cancel_during_writer && family_turns == 1 => { canceled = true; break; }
                Err(error) if missing_selection => {
                    assert!(format!("{error:?}").contains("IFC export omitted selected product"));
                    refused = true;
                    break;
                }
                _ => panic!("unexpected mounted BCF state"),`);
b=once(b,`        assert_eq!((completed, canceled), (!cancel_during_writer, cancel_during_writer));`,`        assert_eq!((completed, canceled, refused), (!cancel_during_writer && !missing_selection, cancel_during_writer, missing_selection));`);
const modified=new Map([[editor,a],[test,b]]);
const section=(p:string,old:string,next:string)=>{if(!old.endsWith("\n")||!next.endsWith("\n")||old.includes("\r")||next.includes("\r"))throw Error("line endings");const x=old.slice(0,-1).split("\n"),y=next.slice(0,-1).split("\n");return `diff --git a/${p} b/${p}\n--- a/${p}\n+++ b/${p}\n@@ -1,${x.length} +1,${y.length} @@\n`+x.map(t=>"-"+t+"\n").join("")+y.map(t=>"+"+t+"\n").join("")};
let count=0;const result=patch.split(/(?=^diff --git )/mu).filter(Boolean).map((part:string)=>{for(const [p,next] of modified)if(part.startsWith(`diff --git a/${p} b/${p}\n`)){count++;return section(p,Buffer.from(before.get(p)!).toString("utf8"),next)}return part}).join("");
if(count!==modified.size)throw Error("section count");
const checked=applyToolingPatchImagesV1(before,result),files=desc.files.map((r:{path:string;pre:string;post:string})=>({...r,post:sha(checked.get(r.path)!)}));
for(const r of files)if(!modified.has(r.path)&&r.post!==desc.files.find((x:{path:string})=>x.path===r.path).post)throw Error("unrelated image changed");
for(const input of desc.inputs??[])if(sha(readFileSync(resolve(root,input.path)))!==input.sha256)throw Error("input changed");
mkdirSync(out);writeFileSync(join(out,"input.patch"),result);writeFileSync(join(out,"patch-stage.json"),JSON.stringify({...desc,patchSha256:sha(result),files},null,2)+"\n");
console.log(JSON.stringify({patchSha256:sha(result),files:files.length,changes:files.filter((r:{path:string})=>modified.has(r.path)),verified:true}));

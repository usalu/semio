import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated");
const [baseStage="zh",outStage="zt"]=process.argv.slice(2);
if(!/^[a-z0-9]{2}$/.test(baseStage)||!/^[a-z0-9]{2}$/.test(outStage))throw Error("stage name changed");
const from=join(gen,baseStage), out=join(gen,outStage);
if(existsSync(out))throw Error("candidate already exists");
const sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
type Row={path:string;pre:string;post:string};
const desc=JSON.parse(readFileSync(join(from,"patch-stage.json"),"utf8"));
const patch=readFileSync(join(from,"input.patch"),"utf8");
if(sha(patch)!==desc.patchSha256)throw Error("upstream patch changed");
const rows:Row[]=desc.files;
const before=new Map<string,Uint8Array>(rows.map(row=>{
 const data=readFileSync(resolve(root,row.path));
 if(sha(data)!==row.pre)throw Error("preimage changed: "+row.path);
 return [row.path,data];
}));
const {applyToolingPatchImagesV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
const upstream=applyToolingPatchImagesV1(before,patch);
for(const row of rows)if(sha(upstream.get(row.path)!)!==row.post)throw Error("upstream image changed: "+row.path);
const layout="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧱️wall-layout/";
const main=layout+"🦀️.rs", joins=layout+"🔗️joins/🦀️.rs";
const current=(path:string)=>Buffer.from(upstream.get(path)!).toString("utf8");
const once=(text:string,before:string,after:string)=>{
 if(text.split(before).length!==2)throw Error("unexpected anchor: "+before.slice(0,100));
 return text.replace(before,after);
};
const testPath=rows.map(row=>row.path).find(path=>current(path).includes("async fn mounted_bcf_issued_read_emits_or_cancels_and_retires"));
if(!testPath)throw Error("issued mounted IFC test changed");
let tests=current(testPath);
const start=tests.indexOf("async fn mounted_bcf_issued_read_emits_or_cancels_and_retires");
const end=tests.indexOf("fn finished(job",start);
if(end<=start)throw Error("mounted IFC acceptance fixture changed");
let fixture=tests.slice(start,end);
fixture=once(fixture,"async fn mounted_bcf_issued_read_emits_or_cancels_and_retires","async fn mounted_ifc_and_bcf_preserve_issued_wall_placements_or_cancel_before_publication");
fixture=once(fixture,"    for (cancel_during_writer, missing_selection) in [(false, false), (true, false), (false, true)] {",`    for (format, cancel_during_writer, missing_selection) in [
        ("ifc2x3", false, false), ("ifc4", false, false),
        ("bcf", false, false), ("bcf", true, false), ("bcf", false, true),
    ] {`);
fixture=once(fixture,'let command = BimCommand::ExportModel(ExportModel { format: "bcf".into(), pressed: None });',"let command = BimCommand::ExportModel(ExportModel { format: format.into(), pressed: None });");
fixture=once(fixture,"        let mut family_turns = 0;","        let mut family_turns = 0;\n        let mut wall_turns = 0;\n        let mut placement_turns = 0;\n        let mut donor_denied = false;");
fixture=once(fixture,"        for _ in 0..10_000 {\n            let result = caller.turn(CLOSE_GRANT, |cx| {",`        let step = |work: &mut ModelExportWork, cx: &mut semio_framework_job::StepContext<'_>| {`);
fixture=once(fixture,`                Ok(work.step(&input, cx))
            }).expect("funded mounted export turn");
            match result {`,`                work.step(&input, cx)
        };
        for _ in 0..100_000 {
            let result = caller.turn(CLOSE_GRANT, |cx| Ok(step(&mut work,cx))).expect("funded mounted export turn");
            match result {`);
fixture=once(fixture,`                    if cancel_during_writer && family_turns == 1 { caller.cancel().cancel().await; }`,`                    if stage == "walls" {
                        wall_turns += 1;
                        if cancel_during_writer && !donor_denied {
                            let denied=RetainedCloneGrant { maximum_items: 0, ..CLOSE_GRANT };
                            let no_write=caller.turn(denied, |cx| {
                                let before=cx.retained_progress();
                                let result=step(&mut work,cx);
                                assert_eq!(cx.retained_progress(),before);
                                Ok(result)
                            }).expect("denied wall placement turn").expect("wall placement is pending");
                            assert!(matches!(no_write,ArtifactCommandWorkStep::Pending { stage: "bim-export-wall-placements", .. }));
                            donor_denied=true;
                            caller.cancel().cancel().await;
                        }
                    }`);
fixture=once(fixture,"                Ok(ArtifactCommandWorkStep::Progress { .. } | ArtifactCommandWorkStep::Pending { .. }) => {}",`                Ok(ArtifactCommandWorkStep::Progress { stage: "bim-export-wall-placements", .. }) => { placement_turns += 1; }
                Ok(ArtifactCommandWorkStep::Progress { .. } | ArtifactCommandWorkStep::Pending { .. }) => {}`);
const bcfAt=fixture.indexOf('                    assert!(filename.ends_with(".bcfzip"));');
const completionAt=fixture.indexOf("                    completed = true;",bcfAt);
if(bcfAt<0||completionAt<=bcfAt)throw Error("paired result assertions changed");
fixture=fixture.slice(0,bcfAt)+`                    if format != "bcf" {
                        let reference=encode(format,snapshot.as_ref(),&fresh(snapshot.as_ref())).expect("whole-stage IFC reference");
                        assert!(filename.ends_with(".ifc"));
                        assert_eq!(mime_type,"application/x-step");
                        assert_eq!(data,&reference.data);
                        assert!(data.contains("IFCWALL"));
                        assert!(data.contains("IFCOPENINGELEMENT"));
                    } else {
`+fixture.slice(bcfAt,completionAt)+`                    }
`+fixture.slice(completionAt);
fixture=once(fixture,"                Err(_) if cancel_during_writer && family_turns == 1 => { canceled = true; break; }","                Err(_) if cancel_during_writer && donor_denied => { canceled = true; break; }");
fixture=once(fixture,"        assert!(family_turns > 0);",`        assert!(family_turns > 0);
        assert!(placement_turns > 0, "mounted wall placement rows were advanced");
        assert!(wall_turns > 0, "mounted wall stages were entered");
        assert_eq!(donor_denied,cancel_during_writer);`);
tests=tests.slice(0,start)+fixture+tests.slice(end);
const changed=new Map([[testPath,tests]]);
function section(path:string,old:string,output:string):string {
 if(!old.endsWith("\n")||!output.endsWith("\n"))throw Error("line ending changed");
 const a=old.slice(0,-1).split("\n"), b=output.slice(0,-1).split("\n");
 const header=["diff --git a/"+path+" b/"+path,"--- a/"+path,"+++ b/"+path,"@@ -1,"+a.length+" +1,"+b.length+" @@"].join("\n")+"\n";
 return header+a.map(line=>"-"+line+"\n").join("")+b.map(line=>"+"+line+"\n").join("");
}
const retained=patch.split(/(?=^diff --git )/mu).filter(part=>![...changed.keys()].some(path=>part.startsWith("diff --git a/"+path+" b/"+path+"\n"))).join("");
const nextPatch=retained+[...changed].map(([path,data])=>section(path,Buffer.from(before.get(path)!).toString("utf8"),data)).join("");
const verified=applyToolingPatchImagesV1(before,nextPatch);
const files=rows.map(row=>{
 const post=sha(verified.get(row.path)!);
 if(post!==(changed.has(row.path)?sha(changed.get(row.path)!):row.post))throw Error("unrelated image changed: "+row.path);
 return {...row,post};
});
for(const input of desc.inputs??[])if(sha(readFileSync(resolve(root,input.path)))!==input.sha256)throw Error("input changed: "+input.path);
mkdirSync(out);
writeFileSync(join(out,"input.patch"),nextPatch);
writeFileSync(join(out,"patch-stage.json"),JSON.stringify({...desc,patchSha256:sha(nextPatch),files},null,2)+"\n");
console.log(JSON.stringify({files:files.length,patchSha256:sha(nextPatch),inputs:desc.inputs?.length??0}));

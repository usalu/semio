import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated");
const [baseStage="ri",outStage="rj"]=process.argv.slice(2);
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
const attach=layout+"🧲️attach/🦀️.rs", attachTests=layout+"🧲️attach/🧪️tests/🔬️unit/🦀️.rs";
let source=current(attach), tests=current(attachTests);
const simple="pub fn simplified(points: Vec<ElevationPoint>) -> Vec<ElevationPoint> {";
let profile=readFileSync(join(import.meta.dir,"ifc-original-attachment-profile.rs.in"),"utf8");
profile=once(profile,"if !self.complete || self.rows.terminal_is_empty() { return None; }","if !self.complete || self.rows.terminal_is_empty() || (self.len != 0 && self.rows.get(0).is_none()) { return None; }");
profile=once(profile,"        self.complete = false;\n        self.rows.close_step(cx)","        let done = self.rows.close_step(cx)?;\n        if done { self.complete = false; }\n        Ok(done)");
source=once(source,simple,profile+`fn profile_duplicate(a: ElevationPoint, b: ElevationPoint) -> bool {
    (a.s - b.s).abs() < 1e-12 && (a.z - b.z).abs() < 1e-12
}

fn profile_collinear(a: ElevationPoint, b: ElevationPoint, c: ElevationPoint) -> bool {
    a.s < b.s - 1e-12 && b.s < c.s - 1e-12 && ((b.z - a.z) * (c.s - b.s) - (c.z - b.z) * (b.s - a.s)).abs() < 1e-12 * (c.s - a.s).max(1.0)
}

`+simple);
source=once(source,"out.last().is_some_and(|last| (last.s - point.s).abs() < 1e-12 && (last.z - point.z).abs() < 1e-12)","out.last().is_some_and(|last| profile_duplicate(*last, point))");
const old="            let collinear = a.s < b.s - 1e-12 && b.s < c.s - 1e-12 && ((b.z - a.z) * (c.s - b.s) - (c.z - b.z) * (b.s - a.s)).abs() < 1e-12 * (c.s - a.s).max(1.0);\n            if !collinear {";
source=once(source,old,"            if !profile_collinear(a,b,c) {");
tests=once(tests,"#[test]\nfn streamed_surface_spans_preserve_hole_limits_and_top_lift() {","#[semio_framework_async_macros::async_test]\nasync fn streamed_surface_spans_preserve_hole_limits_and_top_lift() {");
tests=once(tests,"    assert_eq!(warm.covered,0.6);",`    assert_eq!(warm.covered,0.6);

    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, RetainedCloneGrant};
    use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::wall_layout::attach::OriginalSampledAttachment;
    let grant = RetainedCloneGrant { maximum_items: 32, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
    for cancel_at in [Some(18), None] {
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(91), Generation(1), grant, || Some(1), 1000, 1 << 20);
        let mut profile = OriginalSampledAttachment::new(&axis, 10.0, &surface, true);
        let mut done = false;
        for turn in 0..10_000 {
            if cancel_at == Some(turn) { caller.cancel().cancel().await; }
            match caller.turn(grant, |cx| Ok(profile.step(cx))).expect("original profile turn") {
                Ok(true) => { done = true; break; }
                Ok(false) => {}
                Err(semio_os_kernel::InferenceWorkFailure::Driver(semio_os_kernel::InferenceError::Cancelled)) if cancel_at.is_some() => break,
                Err(error) => panic!("original profile failed: {error:?}"),
            }
        }
        assert_eq!(done,cancel_at.is_none());
        if done {
            let (len,covered)=profile.result().expect("published attachment profile");
            assert_eq!(covered,warm.covered);
            let points=(0..len).map(|row|profile.point(row).expect("published point")).collect::<Vec<_>>();
            assert_eq!(points,warm.points);
            assert!(profile.point(len).is_none());
        } else {
            assert!(profile.result().is_none());
        }
        for _ in 0..100_000 {
            if profile.terminal_is_empty() { break; }
            caller.retirement_turn(grant, |cx| Ok(profile.close_step(cx))).expect("attachment profile close turn").expect("funded attachment profile close");
        }
        assert!(profile.terminal_is_empty());
        assert!(profile.result().is_none());
        caller.retire(grant);
    }`);
const changed=new Map([[attach,source],[attachTests,tests]]);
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

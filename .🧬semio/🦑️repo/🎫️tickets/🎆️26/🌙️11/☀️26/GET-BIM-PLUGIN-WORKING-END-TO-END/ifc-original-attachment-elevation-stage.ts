import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated");
const [baseStage="rj",outStage="rk"]=process.argv.slice(2);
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
const at=source.indexOf("/// 📈️ The height of an elevation edge at");
const end=source.indexOf("/// ✂️ The breakpoints",at);
if(at<0||end<=at)throw Error("warm elevation lookup anchors changed");
let elevation=readFileSync(join(import.meta.dir,"ifc-original-attachment-elevation.rs.in"),"utf8");
elevation=once(elevation,"if b.s - a.s <= 1e-12","if !(b.s - a.s > 1e-12)");
source=source.slice(0,at)+elevation+`/// 📈️ The height of an elevation edge at \`s\`, continued with the nearest segment outside the interval.
pub fn elevation_at(points: &[ElevationPoint], s: f64) -> f64 {
    let mut search = ElevationSearch::default();
    loop {
        if let Some(value) = search.step(points.len(), |index| points[index], s) { return value; }
    }
}

`+source.slice(end);
source=once(source,"    rows: semio_os_kernel::InferenceValues<ElevationPoint>,","    rows: semio_os_kernel::InferenceValues<ElevationPoint>,\n    source: Option<AttachmentSource>,");
source=once(source,"            rows: Default::default(), extent: 0","            rows: Default::default(), source: None, extent: 0");
source=once(source,"        if !self.rows.admit_source_step(cx)? { return Ok(false); }","        if !self.rows.admit_source_step(cx)? { return Ok(false); }\n        let source = AttachmentSource::capture(cx)?;\n        if self.source.is_some_and(|owned| owned != source) { return Err(ValueError::invariant(\"original attachment profile source changed\").into()); }\n        self.source = Some(source);");
source=once(source,"        if done { self.complete = false; }","        if done { self.complete = false; self.source = None; }");
source=once(source,`            if value < floor + MIN_HEIGHT {
                clamped = true;
                floor + MIN_HEIGHT
            } else {
                value
            }`,`            let (top, modified) = clamp_wall_top(value, floor);
            clamped |= modified;
            top`);
tests=once(tests,"            assert!(profile.point(len).is_none());",`            assert!(profile.point(len).is_none());
            use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::wall_layout::attach::{clamp_wall_top, OriginalAttachmentElevation};
            let shifted=points.iter().map(|point| ElevationPoint { s: point.s, z: point.z - 1.0 }).collect::<Vec<_>>();
            for station in [-2.0, 0.0, 1.0, 5.0, 9.0, 12.0] {
                let mut lookup=OriginalAttachmentElevation::new(&profile,-1.0,99.0,station);
                let mut actual=None;
                for _ in 0..64 {
                    actual=caller.turn(grant, |cx| Ok(lookup.step(cx))).expect("attachment elevation turn").expect("funded attachment elevation");
                    if actual.is_some() { break; }
                }
                assert_eq!(actual,Some(elevation_at(&shifted,station)));
            }
            assert_eq!(clamp_wall_top(1.0,2.0),(2.0+MIN_HEIGHT,true));
            assert_eq!(clamp_wall_top(3.0,2.0),(3.0,false));`);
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

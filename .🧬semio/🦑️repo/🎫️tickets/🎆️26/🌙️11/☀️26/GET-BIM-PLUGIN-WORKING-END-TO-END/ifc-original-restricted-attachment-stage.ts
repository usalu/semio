import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated");
const [baseStage="rk",outStage="rl"]=process.argv.slice(2);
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
let source=current(attach), tests=current(attachTests), wall=current(main);
const start=source.indexOf("/// 🗃️ Publishes a sampled profile"), end=source.indexOf("fn profile_duplicate(",start);
if(start<0||end<=start)throw Error("funded profile staging anchor changed");
let sampler=source.slice(start,end);
sampler=once(sampler,"    rows: semio_os_kernel::InferenceValues<ElevationPoint>,","    stack: FundedElevationPoints,");
sampler=once(sampler,"    len: usize,\n    dedup_checked: bool,\n    ready: bool,\n","");
sampler=once(sampler,"rows: Default::default(), source: None","stack: Default::default(), source: None");
sampler=once(sampler,"next: 0, len: 0, dedup_checked: false, ready: false","next: 0");
const pushStart=sampler.indexOf("            if let Some(point) = self.pending[self.next]");
const pushEnd=sampler.indexOf("            if !cx.charge_work_unit()",sampler.indexOf("                return Ok(false);\n            }",pushStart));
if(pushStart<0||pushEnd<=pushStart)throw Error("sample profile normalization block changed");
sampler=sampler.slice(0,pushStart)+`            if self.pending[self.next].is_some() {
                if self.stack.push_step(&mut self.pending[self.next],cx)? {
                    self.next += 1;
                }
                return Ok(false);
            }
`+sampler.slice(pushEnd);
const resetStart=sampler.indexOf("    fn finish_point("), resetEnd=sampler.indexOf("    /// 📏️ Reads",resetStart);
if(resetStart<0||resetEnd<=resetStart)throw Error("sample profile reset anchor changed");
sampler=sampler.slice(0,resetStart)+sampler.slice(resetEnd);
sampler=once(sampler,"        if !self.complete || self.rows.terminal_is_empty() || (self.len != 0 && self.rows.get(0).is_none()) { return None; }\n        Some((self.len,","        if !self.complete { return None; }\n        Some((self.stack.result_len()?,");
sampler=sampler.replaceAll("self.rows","self.stack.rows");
source=source.slice(0,start)+readFileSync(join(import.meta.dir,"ifc-original-restricted-attachment.rs.in"),"utf8")+sampler+source.slice(end);
tests=once(tests,"            assert_eq!(clamp_wall_top(1.0,2.0),(2.0+MIN_HEIGHT,true));",`            use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::wall_layout::attach::OriginalRestrictedAttachment;
            let mut trimmed = OriginalRestrictedAttachment::new(&profile, -1.0, 99.0, (0.5, 9.5)).expect("wall has a full-thickness interval");
            for _ in 0..10_000 {
                if caller.turn(grant, |cx| Ok(trimmed.step(cx))).expect("attachment window turn").expect("funded attachment window") { break; }
            }
            let (len, flat) = trimmed.result().expect("published attachment window");
            let restricted_points = (0..len).map(|row| trimmed.point(row).expect("published restricted point")).collect::<Vec<_>>();
            assert_eq!(restricted_points, restricted(&shifted, 0.5, 9.5));
            assert_eq!(flat, None);
            for _ in 0..100_000 {
                if trimmed.terminal_is_empty() { break; }
                caller.retirement_turn(grant, |cx| Ok(trimmed.close_step(cx))).expect("attachment window close turn").expect("funded attachment window close");
            }
            assert!(trimmed.terminal_is_empty());
            assert!(trimmed.result().is_none());
            assert_eq!(clamp_wall_top(1.0,2.0),(2.0+MIN_HEIGHT,true));`);
const faceStart=wall.indexOf("pub fn face_ends("), faceEnd=wall.indexOf("/// 🧮️ The layout of wall",faceStart);
if(faceStart<0||faceEnd<=faceStart)throw Error("wall face-stations changed");
wall=wall.slice(0,faceStart)+`pub fn face_ends(layout: &WallLayout, axis: &Axis) -> Option<FaceEnds> {
    if layout.footprint.is_empty() { return None; }
    view_face_ends(axis, layout.length, (layout.offset_left, layout.offset_right), [&layout.left_face, &layout.right_face].map(|face| {
        [face.start, face.end].map(|point| Point::new(point.x, point.y))
    }))
}

/// ✂️ The same full-thickness interval derived directly from a source-owned wall shape.
pub fn shape_face_ends(shape: &WallShape, axis: &Axis) -> Option<FaceEnds> {
    let plan = shape.plan?;
    view_face_ends(axis, shape.length, (shape.offset_left, shape.offset_right), [plan.left, plan.right].map(|face| [face.start, face.end]))
}

fn view_face_ends(axis: &Axis, length: f64, offsets: (f64, f64), ends: [[Point; 2]; 2]) -> Option<FaceEnds> {
    let axis = seg(axis);
    let (left, right) = (axis.offset(offsets.0)?, axis.offset(-offsets.1)?);
    let [a,b] = ends[0].map(|point| fraction(&left, point) * length);
    let [c,d] = ends[1].map(|point| fraction(&right, point) * length);
    Some(FaceEnds { left: (a,b), right: (c,d) })
}

`+wall.slice(faceEnd);
const changed=new Map([[main,wall],[attach,source],[attachTests,tests]]);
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

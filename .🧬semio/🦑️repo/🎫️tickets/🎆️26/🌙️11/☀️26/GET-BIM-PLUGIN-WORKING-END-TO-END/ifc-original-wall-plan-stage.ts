import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated");
const [baseStage="ql",outStage="qn"]=process.argv.slice(2);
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
let m=current(main);
const once=(text:string,before:string,after:string)=>{
 if(text.split(before).length!==2)throw Error("unexpected anchor: "+before.slice(0,100));
 return text.replace(before,after);
};
const trimAt=m.indexOf("pub struct OriginalWallTrims");
const next=m.indexOf("/// 🧱️ The plan bands",trimAt);
if(trimAt<0||next<=trimAt)throw Error("trim outline changed");
let owned=m.slice(trimAt,next);
owned=once(owned,"    values: semio_os_kernel::InferenceValues<joins::Trim>,",`    values: semio_os_kernel::InferenceValues<joins::Trim>,
    plan: semio_os_kernel::InferenceValues<Option<WallPlan>>,
    pending_plan: Option<Option<WallPlan>>,`);
owned=once(owned,"        if self.endpoint == 2 {\n            return Ok(true);\n        }",`        if self.endpoint == 2 {
            if !self.plan.admit_source_step(cx)? || !self.plan.initialize_step(1, cx)? {
                return Ok(false);
            }
            if self.plan.get(0).is_some() {
                return Ok(true);
            }
            if self.pending_plan.is_some() {
                return self.plan.publish_step(0, &mut self.pending_plan, cx);
            }
            if !cx.charge_work_unit() {
                return Ok(false);
            }
            let start = self.values.get(0).copied().ok_or_else(|| ValueError::invariant("original wall plan start has retired"))?;
            let end = self.values.get(1).copied().ok_or_else(|| ValueError::invariant("original wall plan end has retired"))?;
            self.pending_plan = Some(wall_plan(&own, start, end));
            return Ok(false);
        }`);
const reader="    /// 📏️ Quotes the next owned trim, page or source-loan return.";
owned=once(owned,reader,`    /// 📐️ Reads the four-vertex plan under the issuing lease. A published empty plan means a face collapsed.
    pub fn plan(
        &self,
        read: &semio_os_kernel::os_store::snapshot_read::SnapshotRead<ModelSnapshot>,
    ) -> Option<Option<WallPlan>> {
        self.get(read, joins::Tip::Start)?;
        self.get(read, joins::Tip::End)?;
        self.plan.get(0).copied()
    }

`+reader);
owned=once(owned,"        if self.values.terminal_is_empty() { Ok(Default::default()) } else { self.values.retirement_demands(body) }",`        if !self.plan.terminal_is_empty() { return self.plan.retirement_demands(body); }
        if self.values.terminal_is_empty() { Ok(Default::default()) } else { self.values.retirement_demands(body) }`);
owned=once(owned,"        if !self.values.terminal_is_empty() && !self.values.close_step(cx)? {",`        if !self.plan.terminal_is_empty() && !self.plan.close_step(cx)? {
            return Ok(false);
        }
        if !self.values.terminal_is_empty() && !self.values.close_step(cx)? {`);
owned=once(owned,"            self.source = None;\n            self.pending = None;\n            self.node = None;",`            self.source = None;
            self.pending = None;
            self.pending_plan = None;
            self.node = None;`);
owned=once(owned,"        self.source.is_none() && self.values.terminal_is_empty()","        self.source.is_none() && self.values.terminal_is_empty() && self.plan.terminal_is_empty()");
m=m.slice(0,trimAt)+owned+m.slice(next);
const faceAt="fn face_curve(face: &BulgeSeg) -> FaceCurve {";
m=once(m,faceAt,`/// 🗺️ The four curved edges, trimmed faces and area used by a wall layout.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WallPlan {
    pub left: BulgeSeg,
    pub right: BulgeSeg,
    pub outline: [(Point, f64); 4],
    pub area: f64,
}

impl semio_framework_value::retirement::RetireOwned for WallPlan {
    type RetirementCursor = semio_framework_value::retirement::Leaf<Self>;
    fn retirement_seed(self) -> Self::RetirementCursor { semio_framework_value::retirement::leaf(self) }
    fn controlled_retirement_supported() -> bool { true }
    fn retirement_element_copy_bytes() -> usize { std::mem::size_of::<Self>() }
}

fn wall_plan(band: &Band, start: joins::Trim, end: joins::Trim) -> Option<WallPlan> {
    let joins::Footprint { left, right, outline } = joins::footprint(band, start, end)?;
    let vertices = outline.map(|(point, bulge)| loops::Vertex { point, bulge });
    Some(WallPlan { left, right, outline, area: loops::area(&vertices) })
}

`+faceAt);
m=once(m,"let placed = joined.as_ref().and_then(|joined| joins::footprint(&bands[id], joined.start, joined.end));","let placed = joined.as_ref().and_then(|joined| wall_plan(&bands[id], joined.start, joined.end));");
m=once(m,"        let outline: Vec<loops::Vertex> = placed.outline.iter().map(|(point, bulge)| loops::Vertex { point: *point, bulge: *bulge }).collect();\n","");
m=once(m,"layout.footprint_area = loops::area(&outline);","layout.footprint_area = placed.area;");
const testPath=rows.map(row=>row.path).find(path=>current(path).includes("both issued wall trims publish"));
if(!testPath)throw Error("issued House test changed");
let tests=current(testPath);
tests=once(tests,"                assert!(trims.get(&read, Tip::End).is_none());\n                let mut done = false;",`                assert!(trims.get(&read, Tip::End).is_none());
                assert!(trims.plan(&read).is_none());
                let mut done = false;`);
tests=once(tests,"                assert_ne!(warm.start.left, warm.end.left);",`                assert_ne!(warm.start.left, warm.end.left);
                let plan = trims.plan(&read).expect("funded plan is published").expect("south wall has a footprint");
                let warm_bands = storey_bands(snapshot.as_ref(), "st-ground");
                let old_plan = joins::footprint(&warm_bands["w-ground-south"], warm.start, warm.end).expect("south wall ring");
                assert_eq!((plan.left, plan.right, plan.outline), (old_plan.left, old_plan.right, old_plan.outline));
                assert!((plan.area - 2.3775).abs() < 1e-12, "House south plan area agrees with the independent fixture");`);
tests=once(tests,"                assert!(trims.terminal_is_empty(), \"trim rows and original source close\");",`                assert!(trims.terminal_is_empty(), "trim and plan rows and original source close");
                assert!(trims.plan(&read).is_none());`);
const changed=new Map([[main,m],[testPath,tests]]);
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

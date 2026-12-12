import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";

const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated");
const [baseStage="q5",outStage="q7"]=process.argv.slice(2);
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
const original=new Map([main,joins].map(path=>[path,readFileSync(resolve(root,path),"utf8")]));
const current=(path:string)=>upstream.has(path)?Buffer.from(upstream.get(path)!).toString("utf8"):original.get(path)!;
const splice=(s:string,anchor:string,next:string)=>{
 if(s.split(anchor).length!==2)throw Error("expected one anchor: "+anchor.slice(0,120));
 return s.replace(anchor,next);
};

let j=current(joins);
j=splice(j,"{bulge_from_sweep, intersect, nearest_intersection, BulgeSeg, Extent}","{bulge_from_sweep, intersections, nearest_intersection, BulgeSeg, Extent}");
j=splice(j,"fn crossings(a: &Band, b: &Band) -> Vec<Point> {\n    intersect(&a.axis, &b.axis, Extent::Bounded).into_iter().filter(|hit| a.interior(hit.ta) && b.interior(hit.tb)).map(|hit| hit.point).collect()\n}",
 "fn crossings<'a>(a: &'a Band, b: &'a Band) -> impl Iterator<Item = Point> + 'a {\n    intersections(&a.axis, &b.axis, Extent::Bounded).filter(move |hit| a.interior(hit.ta) && b.interior(hit.tb)).map(|hit| hit.point)\n}");
j=splice(j,"!crossings(a, b).is_empty()","crossings(a, b).next().is_some()");

let m=current(main);
m=splice(m,"InferenceValues<Option<Band>>","InferenceValues<Option<(Band, [f64; 4])>>");
m=splice(m,"pending: Option<Option<Band>>,","pending: Option<Option<(Band, [f64; 4])>>,");
m=splice(m,"self.pending = Some(Some(Band { axis, left, right, start_join: wall.start_join, end_join: wall.end_join }));",[
 "let rect = axis.bounds();",
 "                    let bounds = [rect.x0() - JOIN_TOLERANCE, rect.y0() - JOIN_TOLERANCE, rect.x1() + JOIN_TOLERANCE, rect.y1() + JOIN_TOLERANCE];",
 "                    self.pending = Some(Some((Band { axis, left, right, start_join: wall.start_join, end_join: wall.end_join }, bounds)));",
].join("\n"));
m=splice(m,"self.values.get(ordinal).copied()","self.values.get(ordinal).map(|row| row.as_ref().map(|(band, _)| *band))");
const anchor="/// 🧱️ The plan bands of the walls of one storey";
const addition="\n#[derive(Clone, Copy, PartialEq, Eq, semio_framework_value::RetireOwned)]\nenum WallContact {\n    Outside,\n    SameStorey,\n    Direct,\n}\n\n/// 🗺️ Publishes the direct and two-touch neighbours of one wall, keyed by source ordinal.\n#[derive(Default)]\npub struct OriginalWallNeighbourhood {\n    direct: semio_os_kernel::InferenceValues<WallContact>,\n    neighbours: semio_os_kernel::InferenceValues<bool>,\n    source: Option<BandSource>,\n    target: usize,\n    row: usize,\n    scan: usize,\n    collecting: bool,\n    direct_pending: Option<WallContact>,\n    neighbour_pending: Option<bool>,\n}\n\nimpl OriginalWallNeighbourhood {\n    /// 🔎️ Examines one storey-key byte or contact pair per funded turn.\n    pub fn step(\n        &mut self,\n        bands: &OriginalWallBands,\n        read: &semio_os_kernel::os_store::snapshot_read::SnapshotRead<ModelSnapshot>,\n        target: usize,\n        cx: &mut semio_framework_job::StepContext<'_>,\n    ) -> Result<bool, semio_os_kernel::InferenceWorkFailure> {\n        use semio_framework_value::ValueError;\n        if cx.is_cancelled() {\n            return Err(semio_os_kernel::InferenceError::Cancelled.into());\n        }\n        let source = bands.source.ok_or_else(|| ValueError::invariant(\"original wall neighbourhood requires admitted bands\"))?;\n        if read.lease_identity() != Some(source.lease)\n            || source.operation != cx.operation() || source.generation != cx.generation()\n            || source.parent != cx.original_source_parent()?.source_identity()?\n            || !read.commit_authority_matches(source.generation.0, source.revision)\n            || self.source.is_some_and(|owned| owned != source || target != self.target)\n        {\n            return Err(ValueError::invariant(\"original wall neighbourhood source changed\").into());\n        }\n        let snapshot = read.try_get().ok_or_else(|| ValueError::invariant(\"original wall neighbourhood read retired\"))?;\n        let count = snapshot.walls.len();\n        if target >= count {\n            return Err(ValueError::invariant(\"original wall neighbourhood target is missing\").into());\n        }\n        if bands.ordinal != count {\n            return Ok(false);\n        }\n        if self.source.is_none() {\n            self.direct.admit_source_step(cx)?;\n            if !self.direct.terminal_is_empty() {\n                self.source = Some(source);\n                self.target = target;\n                self.collecting = true;\n            }\n            return Ok(false);\n        }\n        if !self.direct.admit_source_step(cx)? || !self.direct.initialize_step(count, cx)? {\n            return Ok(false);\n        }\n        if self.collecting {\n            if self.row == count {\n                if cx.charge_work_unit() {\n                    self.collecting = false;\n                    self.row = 0;\n                    self.scan = 0;\n                }\n            } else if self.direct_pending.is_some() {\n                if self.direct.publish_step(self.row, &mut self.direct_pending, cx)? {\n                    self.row += 1;\n                    self.scan = 0;\n                }\n            } else if cx.charge_work_unit() {\n                let (_, ours) = snapshot.walls.get_index(target).ok_or_else(|| ValueError::invariant(\"original target wall is missing\"))?;\n                let (_, other) = snapshot.walls.get_index(self.row).ok_or_else(|| ValueError::invariant(\"original neighbour wall is missing\"))?;\n                let a = bands.values.get(target).and_then(Option::as_ref);\n                let b = bands.values.get(self.row).and_then(Option::as_ref);\n                self.direct_pending = match (a, b) {\n                    (Some(a), Some(b)) if target != self.row => {\n                        let left = ours.storey.as_bytes().get(self.scan);\n                        let right = other.storey.as_bytes().get(self.scan);\n                        if left != right { Some(WallContact::Outside) }\n                        else if left.is_some() { self.scan += 1; None }\n                        else if indexed_touch(a, b) { Some(WallContact::Direct) }\n                        else { Some(WallContact::SameStorey) }\n                    }\n                    _ => Some(WallContact::Outside),\n                };\n            }\n            return Ok(false);\n        }\n        if !self.neighbours.admit_source_step(cx)? || !self.neighbours.initialize_step(count, cx)? {\n            return Ok(false);\n        }\n        if self.row == count {\n            return Ok(true);\n        }\n        if self.neighbour_pending.is_some() {\n            if self.neighbours.publish_step(self.row, &mut self.neighbour_pending, cx)? {\n                self.row += 1;\n                self.scan = 0;\n            }\n            return Ok(false);\n        }\n        if !cx.charge_work_unit() {\n            return Ok(false);\n        }\n        self.neighbour_pending = match self.direct.get(self.row) {\n            Some(WallContact::Direct) => Some(true),\n            Some(WallContact::Outside) => Some(false),\n            Some(WallContact::SameStorey) if self.scan == count => Some(false),\n            Some(WallContact::SameStorey) => {\n                let other = self.scan;\n                self.scan += 1;\n                if self.direct.get(other) != Some(&WallContact::Direct) {\n                    None\n                } else {\n                    let a = bands.values.get(self.row).and_then(Option::as_ref).ok_or_else(|| ValueError::invariant(\"original neighbour band is missing\"))?;\n                    let b = bands.values.get(other).and_then(Option::as_ref).ok_or_else(|| ValueError::invariant(\"original direct band is missing\"))?;\n                    indexed_touch(a, b).then_some(true)\n                }\n            }\n            None => return Err(ValueError::invariant(\"original neighbour contact row is missing\").into()),\n        };\n        Ok(false)\n    }\n\n    /// 📍️ Reads a published neighbour flag under the same issued snapshot.\n    pub fn includes(\n        &self,\n        read: &semio_os_kernel::os_store::snapshot_read::SnapshotRead<ModelSnapshot>,\n        ordinal: usize,\n    ) -> Option<bool> {\n        let source = self.source?;\n        if read.lease_identity() != Some(source.lease) || read.try_get().is_none()\n            || !read.commit_authority_matches(source.generation.0, source.revision)\n        {\n            return None;\n        }\n        self.neighbours.get(ordinal).copied()\n    }\n\n    /// 📏️ Quotes the next retained neighbourhood ownership class.\n    pub fn retirement_demands(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {\n        if !self.neighbours.terminal_is_empty() { self.neighbours.retirement_demands(body) }\n        else if !self.direct.terminal_is_empty() { self.direct.retirement_demands(body) }\n        else { Ok(Default::default()) }\n    }\n\n    /// ♻️ Returns the expanded and direct source loans under the Original parent.\n    pub fn close_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_os_kernel::InferenceWorkFailure> {\n        use semio_framework_value::ValueError;\n        if let Some(source) = self.source {\n            if source.operation != cx.operation() || source.generation != cx.generation()\n                || source.parent != cx.original_source_parent()?.source_identity()?\n            {\n                return Err(ValueError::invariant(\"original wall neighbourhood retirement caller changed\").into());\n            }\n        }\n        if !self.neighbours.terminal_is_empty() {\n            self.neighbours.close_step(cx)?;\n            return Ok(false);\n        }\n        if !self.direct.terminal_is_empty() {\n            self.direct.close_step(cx)?;\n            return Ok(false);\n        }\n        if self.source.is_some() {\n            if cx.retirement_should_yield() { return Ok(false); }\n            cx.consume_fuel(1);\n            self.source = None;\n            self.direct_pending = None;\n            self.neighbour_pending = None;\n        }\n        Ok(true)\n    }\n\n    /// 🪹️ Reports whether both retained neighbourhood projections are closed.\n    pub fn terminal_is_empty(&self) -> bool {\n        self.source.is_none() && self.direct.terminal_is_empty() && self.neighbours.terminal_is_empty()\n    }\n}\n\nfn indexed_touch(a: &(Band, [f64; 4]), b: &(Band, [f64; 4])) -> bool {\n    let (a_band, a_box) = a;\n    let (b_band, b_box) = b;\n    a_box[0] <= b_box[2] && b_box[0] <= a_box[2] &&\n    a_box[1] <= b_box[3] && b_box[1] <= a_box[3] &&\n    joins::touches(a_band, b_band)\n}\n";
m=splice(m,anchor,addition+"\n"+anchor);
const changed=new Map([[main,m],[joins,j]]);
function section(path:string,old:string,output:string):string {
 if(!old.endsWith("\n")||!output.endsWith("\n"))throw Error("line ending changed");
 const a=old.slice(0,-1).split("\n"), b=output.slice(0,-1).split("\n");
 const header=["diff --git a/"+path+" b/"+path,"--- a/"+path,"+++ b/"+path,"@@ -1,"+a.length+" +1,"+b.length+" @@"].join("\n")+"\n";
 return header+a.map(line=>"-"+line+"\n").join("")+b.map(line=>"+"+line+"\n").join("");
}
const retained=patch.split(/(?=^diff --git )/mu).filter(part=>![...changed.keys()].some(path=>part.startsWith("diff --git a/"+path+" b/"+path+"\n"))).join("");
const nextPatch=retained+[...changed].map(([path,data])=>section(path,original.get(path)!,data)).join("");
for(const [path,data] of original)before.set(path,Buffer.from(data));
const verified=applyToolingPatchImagesV1(before,nextPatch);
for(const row of rows)if(!changed.has(row.path)&&sha(verified.get(row.path)!)!==row.post)throw Error("unrelated image changed: "+row.path);
const files=rows.filter(row=>!changed.has(row.path)).concat([...changed].map(([path,data])=>{
 if(sha(verified.get(path)!)!==sha(data))throw Error("wall patch mismatch: "+path);
 return {path,pre:sha(original.get(path)!),post:sha(data)};
}));
for(const input of desc.inputs??[])if(sha(readFileSync(resolve(root,input.path)))!==input.sha256)throw Error("input changed: "+input.path);
mkdirSync(out);
writeFileSync(join(out,"input.patch"),nextPatch);
writeFileSync(join(out,"patch-stage.json"),JSON.stringify({...desc,patchSha256:sha(nextPatch),files},null,2)+"\n");
console.log(JSON.stringify({files:files.length,patchSha256:sha(nextPatch),inputs:desc.inputs?.length??0}));

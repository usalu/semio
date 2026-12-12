import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated");
const [baseStage="tc",outStage="td"]=process.argv.slice(2);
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
const path=rows.map(row=>row.path).find(path=>path.endsWith("🧲️attach/🦀️.rs")&&!path.includes("🧪️tests"));
const test=rows.map(row=>row.path).find(path=>path.endsWith("🧲️attach/🧪️tests/🔬️unit/🦀️.rs"));
if(!path||!test)throw Error("attach file roster changed");
let source=current(path);
source=once(source,`pub struct OriginalWallElevationGrid<'a> {
    top: Option<&'a OriginalRestrictedAttachment>,
    base: Option<&'a OriginalRestrictedAttachment>,`,`pub struct OriginalWallElevationGrid {
    top: Option<OriginalRestrictedAttachment>,
    base: Option<OriginalRestrictedAttachment>,
    axis: Axis,`);
const ga=source.indexOf("impl<'a> OriginalWallElevationGrid");
const gb=source.indexOf("/// 🗃️ Owns a surface",ga);
if(ga<0||gb<=ga)throw Error("owned elevation grid anchor changed");
let grid=source.slice(ga,gb);
grid=once(grid,`impl<'a> OriginalWallElevationGrid<'a> {
    /// 🎫️ Selects the wall's ends, profile boundaries and curved-axis subdivision stations.
    pub fn new(
        shape: super::WallShape, axis: &Axis, flat_base: f64, flat_top: f64,
        base: Option<&'a OriginalRestrictedAttachment>,
        top: Option<&'a OriginalRestrictedAttachment>,
    ) -> Self {
        let ends`,`impl OriginalWallElevationGrid {
    /// 🎫️ Takes the finished edges and selects the wall's ordered station boundaries.
    pub fn adopt_edges(
        shape: super::WallShape,
        axis: &Axis,
        flat_base: f64,
        flat_top: f64,
        base: &mut Option<OriginalRestrictedAttachment>,
        top: &mut Option<OriginalRestrictedAttachment>,
        cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<Option<Self>, semio_os_kernel::InferenceWorkFailure> {
        use semio_framework_value::ValueError;
        if cx.is_cancelled() { return Err(semio_os_kernel::InferenceError::Cancelled.into()); }
        let source = AttachmentSource::capture(cx)?;
        if [base.as_ref(), top.as_ref()].into_iter().flatten().any(|edge| edge.source != source || edge.result().is_none()) {
            return Err(ValueError::invariant("original wall elevation grid edge is unavailable").into());
        }
        if !cx.charge_retained_item(std::mem::size_of::<Option<Self>>(), 0, 0)? { return Ok(None); }
        let ends`);
grid=once(grid,`        Self {
            top, base, flat_top, flat_base, shape, ends, fixed, fixed_len, scans: [0; 3], count: 0,
            rows: Default::default(), source: None, point: None, pending: None, previous: None,
            bases_min: f64::INFINITY, tops_max: f64::NEG_INFINITY, integrals: [-0.0; 3], clamped: false, complete: false,
        }`,`        Ok(Some(Self {
            top: top.take(), base: base.take(), axis: axis.clone(), flat_top, flat_base, shape, ends, fixed, fixed_len, scans: [0; 3], count: 0,
            rows: Default::default(), source, point: None, pending: None, previous: None,
            bases_min: f64::INFINITY, tops_max: f64::NEG_INFINITY, integrals: [-0.0; 3], clamped: false, complete: false,
        }))`);
grid=once(grid,`        let source = AttachmentSource::capture(cx)?;
        if self.source.is_some_and(|owned| owned != source)
            || [self.base,self.top].into_iter().flatten().any(|edge| edge.profile.source != Some(source))
        {`,`        if self.source != AttachmentSource::capture(cx)? {`);
grid=once(grid,"        self.source = Some(source);\n","");
grid=grid.replaceAll("OriginalRestrictedAttachment<'_, '_>","OriginalRestrictedAttachment")
 .replaceAll("read(self.base,self.flat_base)","read(self.base.as_ref(),self.flat_base)")
 .replaceAll("read(self.top,self.flat_top)","read(self.top.as_ref(),self.flat_top)")
 .replaceAll("Self::edge_at(self.base,", "Self::edge_at(self.base.as_ref(),")
 .replaceAll("Self::edge_at(self.top,", "Self::edge_at(self.top.as_ref(),")
 .replaceAll("self.base.and_then(", "self.base.as_ref().and_then(")
 .replaceAll("self.top.and_then(", "self.top.as_ref().and_then(");
grid=once(grid,`        if self.rows.terminal_is_empty() { Ok(Default::default()) } else { self.rows.retirement_demands(body) }
    }

    /// ♻️ Returns the grid rows before either restricted edge retires.
    pub fn close_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_os_kernel::InferenceWorkFailure> {
        if self.rows.terminal_is_empty() { return Ok(true); }
        let done = self.rows.close_step(cx)?;
        if done { self.complete = false; self.source = None; }
        Ok(done)
    }

    /// 🪹️ Reports whether the grid rows and source custody have closed.
    pub fn terminal_is_empty(&self) -> bool { self.rows.terminal_is_empty() }`,`        if !self.rows.terminal_is_empty() { return self.rows.retirement_demands(body); }
        self.top.as_ref().or(self.base.as_ref()).map_or_else(|| Ok(Default::default()), |edge| edge.retirement_demands(body))
    }

    /// ♻️ Returns the grid rows before either restricted edge retires.
    pub fn close_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_os_kernel::InferenceWorkFailure> {
        use semio_framework_value::ValueError;
        if self.terminal_is_empty() { return Ok(true); }
        if self.source != AttachmentSource::capture(cx)? {
            return Err(ValueError::invariant("original wall elevation grid retirement source changed").into());
        }
        self.complete = false;
        if !self.rows.terminal_is_empty() {
            self.rows.close_step(cx)?;
            return Ok(false);
        }
        for edge in [&mut self.top, &mut self.base] {
            if let Some(owner) = edge.as_mut() {
                if owner.close_step(cx)? { *edge = None; }
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// 🪹️ Reports whether the grid rows and both edge owners have retired.
    pub fn terminal_is_empty(&self) -> bool { self.rows.terminal_is_empty() && self.top.is_none() && self.base.is_none() }`);
source=source.slice(0,ga)+grid+source.slice(gb);
source=once(source,`    rows: semio_os_kernel::InferenceValues<WallElevationStation>,
    source: Option<AttachmentSource>,`,`    rows: semio_os_kernel::InferenceValues<WallElevationStation>,
    source: AttachmentSource,`);
source=once(source,`pub struct OriginalWallVolume<'a,'b> {
    grid: &'a OriginalWallElevationGrid<'b>,
    footprint: FootprintChords,
    station: Station<'a>,`,`pub struct OriginalWallVolume {
    grid: Option<OriginalWallElevationGrid>,
    footprint: FootprintChords,`);
source=once(source,`impl<'a,'b> OriginalWallVolume<'a,'b> {
    /// 🎫️ Selects the issued grid's footprint and the station axis.
    pub fn new(grid: &'a OriginalWallElevationGrid<'b>, axis: &'a Axis) -> Option<Self> {
        Some(Self { grid, footprint: FootprintChords::new(grid.shape.plan?), station: Station { axis, length: grid.shape.length },
            strip: None, previous: 0, chord: 0, sample: None, scan: 0, volume: 0.0 })
    }`,`impl OriginalWallVolume {
    /// 🎫️ Takes the completed grid and uses its original axis for the footprint strips.
    pub fn adopt_grid(
        donor: &mut Option<OriginalWallElevationGrid>,
        cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<Option<Self>, semio_os_kernel::InferenceWorkFailure> {
        use semio_framework_value::ValueError;
        if cx.is_cancelled() { return Err(semio_os_kernel::InferenceError::Cancelled.into()); }
        let grid = donor.as_ref().ok_or_else(|| ValueError::invariant("original wall volume grid unavailable"))?;
        if grid.source != AttachmentSource::capture(cx)? || grid.result().is_none() {
            return Err(ValueError::invariant("original wall volume grid source changed").into());
        }
        let plan = grid.shape.plan.ok_or_else(|| ValueError::invariant("original wall volume footprint missing"))?;
        if !cx.charge_retained_item(std::mem::size_of::<Option<Self>>(), 0, 0)? { return Ok(None); }
        Ok(Some(Self { grid: donor.take(), footprint: FootprintChords::new(plan),
            strip: None, previous: 0, chord: 0, sample: None, scan: 0, volume: 0.0 }))
    }`);
source=once(source,`        if self.grid.source != Some(AttachmentSource::capture(cx)?) {
            return Err(ValueError::invariant("original wall volume source changed").into());
        }
        let (count,_) = self.grid.result().ok_or_else(|| ValueError::invariant("original wall volume grid unavailable"))?;`,`        let grid = self.grid.as_ref().ok_or_else(|| ValueError::invariant("original wall volume grid retired"))?;
        if grid.source != AttachmentSource::capture(cx)? {
            return Err(ValueError::invariant("original wall volume source changed").into());
        }
        let (count, _) = grid.result().ok_or_else(|| ValueError::invariant("original wall volume grid unavailable"))?;
        let station = Station { axis: &grid.axis, length: grid.shape.length };`);
source=source.replaceAll("self.grid.station(index)","grid.station(index)").replaceAll("self.station.of(center)","station.of(center)").replaceAll("self.station.beyond(","station.beyond(");
const volumeEnd="\n}\n\nfn strip_height";
source=once(source,volumeEnd,`
    /// 📖️ Reads the underlying issued station grid for geometry and opening consumers.
    pub fn grid(&self) -> Option<&OriginalWallElevationGrid> {
        self.grid.as_ref().filter(|grid| grid.result().is_some())
    }

    /// 📦️ Quotes the next owned grid row, edge or surface return.
    pub fn retirement_demands(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        self.grid.as_ref().map_or_else(|| Ok(Default::default()), |grid| grid.retirement_demands(body))
    }

    /// ♻️ Retires the grid and all its transferred attachment owners.
    pub fn close_step(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_os_kernel::InferenceWorkFailure> {
        if let Some(grid) = self.grid.as_mut() {
            if !grid.close_step(cx)? { return Ok(false); }
            self.grid = None;
        }
        Ok(true)
    }

    /// 🪹️ Reports whether the issued grid and its original inputs have retired.
    pub fn terminal_is_empty(&self) -> bool { self.grid.is_none() }
}

fn strip_height`);
let fixture=current(test);
fixture=once(fixture,".expect(\"funded restriction handoff\").expect(\"wall has a full-thickness interval\");",".expect(\"funded restriction handoff\");");
fixture=fixture.replaceAll("Ok(trimmed.step(cx))","Ok(trimmed.as_mut().expect(\"restricted edge\").step(cx))")
 .replaceAll("trimmed.result().expect(\"published attachment window\")","trimmed.as_ref().expect(\"restricted edge\").result().expect(\"published attachment window\")")
 .replaceAll("trimmed.point(row)","trimmed.as_ref().expect(\"restricted edge\").point(row)");
fixture=once(fixture,"            let mut grid = OriginalWallElevationGrid::new(shape, &axis, 2.0, 7.0, None, Some(&trimmed));",`            let mut base = None;
            let mut grid = caller.turn(grant, |cx| Ok(OriginalWallElevationGrid::adopt_edges(shape, &axis, 2.0, 7.0, &mut base, &mut trimmed, cx)))
                .expect("grid handoff").expect("funded grid handoff");
            assert!(trimmed.is_none());`);
fixture=fixture.replaceAll("Ok(grid.step(cx))","Ok(grid.as_mut().expect(\"owned grid\").step(cx))")
 .replaceAll("grid.result().expect(\"published wall elevation grid\")","grid.as_ref().expect(\"owned grid\").result().expect(\"published wall elevation grid\")")
 .replaceAll("grid.station(row)","grid.as_ref().expect(\"owned grid\").station(row)");
fixture=once(fixture,"            let mut volume = OriginalWallVolume::new(&grid, &axis).expect(\"wall has a footprint\");",`            let mut volume = caller.turn(grant, |cx| Ok(OriginalWallVolume::adopt_grid(&mut grid, cx)))
                .expect("volume handoff").expect("funded volume handoff").expect("wall has a footprint");
            assert!(grid.is_none());
            assert_eq!(volume.grid().expect("volume retains grid").result(), Some((station_count, summary)));`);
const retireA=fixture.indexOf("            drop(volume);");
const retireB=fixture.indexOf("            assert_eq!(clamp_wall_top",retireA);
if(retireA<0||retireB<=retireA)throw Error("attachment combined close fixture moved");
fixture=fixture.slice(0,retireA)+`            for _ in 0..100_000 {
                if volume.terminal_is_empty() { break; }
                caller.retirement_turn(grant, |cx| Ok(volume.close_step(cx))).expect("wall profile closure turn").expect("funded wall profile closure");
            }
            assert!(volume.terminal_is_empty());
            assert!(volume.grid().is_none());
`+fixture.slice(retireB);
const changed=new Map([[path,source],[test,fixture]]);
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

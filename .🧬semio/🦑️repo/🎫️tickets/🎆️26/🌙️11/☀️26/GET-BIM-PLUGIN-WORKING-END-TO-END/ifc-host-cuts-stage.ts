import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
const root=process.cwd(), gen=resolve(import.meta.dir,"🗑️generated"), from=join(gen,"sr"), out=join(gen,"su"), sha=(v:Uint8Array|string)=>createHash("sha256").update(v).digest("hex");
if(existsSync(out))throw Error("candidate exists");
const desc=JSON.parse(readFileSync(join(from,"patch-stage.json"),"utf8")),patch=readFileSync(join(from,"input.patch"),"utf8");
if(sha(patch)!==desc.patchSha256)throw Error("sr changed");
const before=new Map<string,Uint8Array>(desc.files.map((r:{path:string;pre:string})=>{const b=readFileSync(resolve(root,r.path));if(sha(b)!==r.pre)throw Error("preimage changed: "+r.path);return [r.path,b]}));
const {applyToolingPatchImagesV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
const images=applyToolingPatchImagesV1(before,patch);for(const r of desc.files)if(sha(images.get(r.path)!)!==r.post)throw Error("sr postimage changed: "+r.path);
const base="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🪟️opening-frames/", source=base+"🦀️.rs", test=base+"🧪️tests/🔬️unit/🦀️.rs";
const once=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("anchor "+a.slice(0,120));return s.replace(a,b)};
let a=Buffer.from(images.get(source)!).toString("utf8"),b=Buffer.from(images.get(test)!).toString("utf8");
const owner=`/// 🧺️ Owns one published valid-or-omitted cut for each source opening of an exact flat wall.
#[derive(Default)]
pub struct OriginalFlatOpeningCuts {
    source: Option<FlatCutSource>,
    host: usize,
    height_bits: u64,
    values: semio_os_kernel::InferenceValues<Option<OpeningCut>>,
    cursor: Option<OriginalFlatOpeningCut>,
    pending: Option<Option<OpeningCut>>,
    target: usize,
    phase: u8,
    closing: bool,
}

impl OriginalFlatOpeningCuts {
    /// ⏱️ Advances one admitted source, row, cut cursor or publication turn.
    pub fn step(&mut self, read: &semio_os_kernel::os_store::snapshot_read::SnapshotRead<ModelSnapshot>, revision: [u8; 32], host: usize, shapes: &OriginalWallShapes, height: f64, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_os_kernel::InferenceWorkFailure> {
        use semio_framework_value::ValueError;
        if self.closing { return Err(ValueError::invariant("original flat cuts are retiring").into()); }
        let source = flat_cut_source(read, revision, cx)?;
        let snapshot = read.try_get().ok_or_else(|| ValueError::invariant("original flat cuts read retired"))?;
        let (host_id, wall) = snapshot.walls.get_index(host).ok_or_else(|| ValueError::invariant("original flat cuts host missing"))?;
        if wall.base_slab.is_some() || matches!(wall.top, TopConstraint::Roof { .. } | TopConstraint::Slab { .. } | TopConstraint::Ceiling { .. }) {
            return Err(ValueError::invariant("original flat cuts require a flat host").into());
        }
        if let Some(bound) = self.source {
            if source != bound || self.host != host || self.height_bits != height.to_bits() { return Err(ValueError::invariant("original flat cuts source or host changed").into()); }
        } else {
            if shapes.get(read, host).is_none() { return Err(ValueError::invariant("original flat cuts shape not published").into()); }
            if !cx.charge_retained_item(std::mem::size_of::<Option<FlatCutSource>>(), 0, 0)? { return Ok(false); }
            self.source = Some(source); self.host = host; self.height_bits = height.to_bits();
            return Ok(false);
        }
        let count = snapshot.openings.len();
        match self.phase {
            0 => { if self.values.admit_source_step(cx)? { self.phase = 1; } }
            1 => { if self.values.initialize_step(count, cx)? { self.phase = 2; } }
            2 => {
                if self.target == count { return Ok(true); }
                let (_, opening) = snapshot.openings.get_index(self.target).ok_or_else(|| ValueError::invariant("original flat cuts opening missing"))?;
                if &opening.host != host_id {
                    if !cx.charge_retained_item(std::mem::size_of::<Option<Option<OpeningCut>>>(), 0, 0)? { return Ok(false); }
                    self.pending = Some(None); self.phase = 5;
                } else if let Some(cursor) = OriginalFlatOpeningCut::new(read, revision, self.target, host, shapes, height, cx)? {
                    self.cursor = Some(cursor); self.phase = 3;
                }
            }
            3 => {
                let cursor = self.cursor.as_mut().ok_or_else(|| ValueError::invariant("original flat cut cursor missing"))?;
                if let Some(value) = cursor.step_for(read, self.target, cx)? {
                    if !cx.charge_retained_item(std::mem::size_of::<Option<Option<OpeningCut>>>(), 0, 0)? { return Ok(false); }
                    self.pending = Some(value); self.phase = 4;
                }
            }
            4 => { if OriginalFlatOpeningCut::close_slot(&mut self.cursor, read, cx)? { self.phase = 5; } }
            5 => { if self.values.publish_step(self.target, &mut self.pending, cx)? { self.phase = 6; } }
            6 => {
                if !cx.charge_work_unit() { return Ok(false); }
                self.target = self.target.checked_add(1).ok_or_else(|| ValueError::invariant("original flat cuts ordinal overflow"))?;
                self.phase = 2;
            }
            _ => return Err(ValueError::invariant("invalid original flat cuts phase").into()),
        }
        Ok(false)
    }

    /// 📖️ Distinguishes an unpublished row from an issued row whose cut is omitted.
    pub fn get(&self, read: &semio_os_kernel::os_store::snapshot_read::SnapshotRead<ModelSnapshot>, host: usize, ordinal: usize) -> Option<Option<OpeningCut>> {
        let source = self.source?;
        if self.closing || self.host != host || read.lease_identity() != Some(source.lease) || !read.commit_authority_matches(source.generation.0, source.revision) || read.try_get().is_none() { return None; }
        self.values.get(ordinal).copied()
    }

    /// 📏️ Quotes the next donor, cursor, value page or fixed source retirement.
    pub fn retirement_demands(&self, bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        if self.pending.is_some() { return Ok(semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Option<Option<OpeningCut>>>(), depth: 1, ..Default::default() }); }
        if self.cursor.is_some() { return Ok(OriginalFlatOpeningCut::retirement_demand()); }
        if !self.values.terminal_is_empty() { return self.values.retirement_demands(bytes); }
        if self.source.is_some() { return Ok(semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Option<FlatCutSource>>(), depth: 1, ..Default::default() }); }
        Ok(Default::default())
    }

    /// ♻️ Returns the donor, cursor and published rows before its fixed source binding.
    pub fn close_step(&mut self, read: &semio_os_kernel::os_store::snapshot_read::SnapshotRead<ModelSnapshot>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_os_kernel::InferenceWorkFailure> {
        use semio_framework_value::ValueError;
        if let Some(source) = self.source {
            if read.lease_identity() != Some(source.lease) || source.operation != cx.operation() || source.generation != cx.generation() || source.parent != cx.original_source_parent()?.source_identity()? {
                return Err(ValueError::invariant("original flat cuts retirement source changed").into());
            }
        }
        self.closing = true;
        if self.pending.is_some() {
            if !cx.charge_retained_item(std::mem::size_of::<Option<Option<OpeningCut>>>(), 0, 0)? { return Ok(false); }
            self.pending = None; return Ok(false);
        }
        if self.cursor.is_some() { OriginalFlatOpeningCut::close_slot(&mut self.cursor, read, cx)?; return Ok(false); }
        if !self.values.terminal_is_empty() { self.values.close_step(cx)?; return Ok(false); }
        if self.source.is_some() {
            if !cx.charge_retained_item(std::mem::size_of::<Option<FlatCutSource>>(), 0, 0)? { return Ok(false); }
            self.source = None; return Ok(false);
        }
        Ok(true)
    }

    /// 🧺️ Whether all donor, cursor, rows and source bindings have retired.
    pub fn terminal_is_empty(&self) -> bool { self.source.is_none() && self.cursor.is_none() && self.pending.is_none() && self.values.terminal_is_empty() }
}

`;
a=once(a,'//#endregion 🔖️Resolution',owner+'//#endregion 🔖️Resolution');
b=once(b,'opening_frames::OriginalFlatOpeningCut, wall_layout::OriginalWallShapes','opening_frames::{OriginalFlatOpeningCut, OriginalFlatOpeningCuts}, wall_layout::OriginalWallShapes');
const anchor='        for (ordinal, (id, opening)) in snapshot.openings.iter().enumerate() {';
const addition=`        for (host, (host_id, _)) in snapshot.walls.iter().enumerate() {
            let height = inferred.wall_layout[host_id].height;
            let mut rows = OriginalFlatOpeningCuts::default();
            assert_eq!(rows.get(&read, host, 0), None, "rows begin unpublished");
            assert!((0..(1 << 18)).any(|_| caller.turn(grant, |cx| Ok(rows.step(&read, revision, host, &shapes, height, cx))).expect("rows turn").expect("rows result")), "rows complete");
            for (ordinal, (id, opening)) in snapshot.openings.iter().enumerate() {
                let expected = if &opening.host == host_id { let f = &inferred.opening_frames[id]; f.valid.then_some(f.cut) } else { None };
                assert_eq!(rows.get(&read, host, ordinal), Some(expected), "{host_id}/{id}");
                assert_eq!(rows.get(&read, host + 1, ordinal), None, "wrong host cannot read");
            }
            while !rows.terminal_is_empty() {
                caller.retirement_turn(grant, |cx| Ok(rows.close_step(&read, cx))).expect("rows close turn").expect("rows close");
            }
            assert_eq!(rows.get(&read, host, 0), None, "retired rows are unavailable");
        }
`;
b=once(b,anchor,addition+anchor);
const modified=new Map([[source,a],[test,b]]);
const section=(p:string,old:string,next:string)=>{if(!old.endsWith("\n")||!next.endsWith("\n")||old.includes("\r")||next.includes("\r"))throw Error("line endings");const x=old.slice(0,-1).split("\n"),y=next.slice(0,-1).split("\n");return `diff --git a/${p} b/${p}\n--- a/${p}\n+++ b/${p}\n@@ -1,${x.length} +1,${y.length} @@\n`+x.map(t=>"-"+t+"\n").join("")+y.map(t=>"+"+t+"\n").join("")};
let count=0;const result=patch.split(/(?=^diff --git )/mu).filter(Boolean).map((part:string)=>{for(const [p,next] of modified)if(part.startsWith(`diff --git a/${p} b/${p}\n`)){count++;return section(p,Buffer.from(before.get(p)!).toString("utf8"),next)}return part}).join("");
if(count!==modified.size)throw Error("section count");
const checked=applyToolingPatchImagesV1(before,result),files=desc.files.map((r:{path:string;pre:string;post:string})=>({...r,post:sha(checked.get(r.path)!)}));
for(const r of files)if(!modified.has(r.path)&&r.post!==desc.files.find((x:{path:string})=>x.path===r.path).post)throw Error("unrelated image changed");
for(const input of desc.inputs??[])if(sha(readFileSync(resolve(root,input.path)))!==input.sha256)throw Error("input changed");
mkdirSync(out);writeFileSync(join(out,"input.patch"),result);writeFileSync(join(out,"patch-stage.json"),JSON.stringify({...desc,patchSha256:sha(result),files},null,2)+"\n");
console.log(JSON.stringify({patchSha256:sha(result),files:files.length,changes:files.filter((r:{path:string})=>modified.has(r.path)),verified:true}));

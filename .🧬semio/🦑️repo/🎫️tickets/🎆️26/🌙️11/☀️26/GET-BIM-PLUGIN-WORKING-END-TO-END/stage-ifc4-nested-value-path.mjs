import {createHash} from "node:crypto";import {mkdir,readFile,writeFile} from "node:fs/promises";import {join} from "node:path";
const g=join(import.meta.dir,"🗑️generated"),stage="house-issued-ifc4-nested-value-path-delta";
const old="566781ea67990159a508e48269f6903b04471ddbb668fb85bd4bfa79e555ca0a",live="df1d1f2d50f53e9f8aa2edb6e438dadabd99fa8b8ff863291095a454efefcc0e";
const path="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🦀️.rs";
const hash=x=>createHash("sha256").update(x).digest("hex");if(hash(await readFile(path))!==live)throw Error("live preimage changed");
let s=await readFile(join(g,"house-paid-ifc2x3-first-wall-brep-delta","objects",old),"utf8");if(hash(s)!==old)throw Error("old object changed");
const a="/// 🧾️ The fixed first BCF 2.1 archive member produced by the ordinary XML codec.";
const insert=`/// 🧭️ A fixed-depth numeric path bound to one original finished IFC4 graph.
pub struct IssuedIfc4ValuePath {
    graph: usize, source: IfcSourceBinding, revision: [u8; 32],
    operation: semio_framework_job::OperationId, generation: semio_framework_job::Generation, parent: usize,
    row: usize, entity: usize, argument: usize, indices: [usize; 16], depth: usize,
}
impl IssuedIfc4ValuePath {
    fn check(&self, graph: &IfcExportDocument, read: &IfcSnapshotRead, cx: &semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::ValueError;
        if graph.identity != self.graph || source_binding(read).map_err(ValueError::invariant)? != self.source
            || !read.commit_authority_matches(cx.generation().0, self.revision)
            || cx.operation() != self.operation || cx.generation() != self.generation
            || cx.original_source_parent()?.source_identity()? != self.parent {
            return Err(ValueError::invariant("issued IFC4 value path authority changed").into());
        }
        graph.document_for_issued_source(read).map_err(ValueError::invariant)?;
        Ok(())
    }
    fn value<'a>(&self, graph: &'a IfcExportDocument, read: &'a IfcSnapshotRead) -> Result<&'a Part21Value, semio_framework_value::ValueError> {
        use semio_framework_value::ValueError;
        let document = graph.document_for_issued_source(read).map_err(ValueError::invariant)?;
        let mut value = document.instances.get(self.row).and_then(|row| row.entities.get(self.entity))
            .and_then(|(_, args)| args.get(self.argument)).ok_or_else(|| ValueError::invariant("issued IFC4 value root changed"))?;
        for index in &self.indices[..self.depth] {
            value = match value {
                Part21Value::List(items) | Part21Value::Typed { items, .. } => items.get(*index),
                _ => None,
            }.ok_or_else(|| ValueError::invariant("issued IFC4 value breadcrumb changed"))?;
        }
        Ok(value)
    }
    /// 🌱️ Admits a numeric root path without copying source values.
    pub fn new(graph: &IfcExportDocument, read: &IfcSnapshotRead, revision: [u8; 32], row: usize, entity: usize, argument: usize, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<Self>, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "issued IFC4 value path cancelled").into()); }
        if graph.schema != Schema::Ifc4 || !read.commit_authority_matches(cx.generation().0, revision) { return Err(ValueError::invariant("issued IFC4 value path source unsupported").into()); }
        graph.document_for_issued_source(read).map_err(ValueError::invariant)?;
        let source = source_binding(read).map_err(ValueError::invariant)?;
        let parent = cx.original_source_parent()?.source_identity()?;
        let owner = Self { graph: graph.identity, source, revision, operation: cx.operation(), generation: cx.generation(), parent, row, entity, argument, indices: [0; 16], depth: 0 };
        owner.value(graph, read)?;
        if !cx.charge_retained_item(size_of::<Option<Self>>(), 0, 0)? { return Ok(None); }
        Ok(Some(owner))
    }
    /// 👁️ Lends the current source value after paying for its bounded path traversal.
    pub fn loan<'a>(&self, graph: &'a IfcExportDocument, read: &'a IfcSnapshotRead, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<&'a Part21Value>, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        self.check(graph, read, cx)?;
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "issued IFC4 value path cancelled").into()); }
        if !cx.charge_work_units((self.depth + 1) as u64) { return Ok(None); }
        Ok(Some(self.value(graph, read)?))
    }
    /// ⬇️ Selects one child under a list or typed wrapper.
    pub fn descend(&mut self, graph: &IfcExportDocument, read: &IfcSnapshotRead, index: usize, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        self.check(graph, read, cx)?;
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "issued IFC4 value path cancelled").into()); }
        if self.depth == self.indices.len() { return Err(ValueError::literal(ValueRefusalKind::DepthLimit, "issued IFC4 value path depth exceeded").into()); }
        if !cx.charge_work_units((self.depth + 1) as u64) { return Ok(false); }
        let items = match self.value(graph, read)? { Part21Value::List(items) | Part21Value::Typed { items, .. } => items, _ => return Err(ValueError::invariant("issued IFC4 value is not a compound").into()) };
        if index >= items.len() { return Err(ValueError::invariant("issued IFC4 child index outside compound").into()); }
        if !cx.charge_retained_item(2 * size_of::<usize>(), 0, 0)? { return Ok(false); }
        self.indices[self.depth] = index; self.depth += 1; Ok(true)
    }
    /// ⬆️ Returns to the containing value.
    pub fn ascend(&mut self, graph: &IfcExportDocument, read: &IfcSnapshotRead, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        self.check(graph, read, cx)?;
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "issued IFC4 value path cancelled").into()); }
        if self.depth == 0 { return Err(ValueError::invariant("issued IFC4 value path is already at root").into()); }
        if !cx.charge_retained_item(size_of::<usize>(), 0, 0)? { return Ok(false); }
        self.depth -= 1; Ok(true)
    }
    /// ♻️ Returns the fixed breadcrumb frame under its original operation.
    pub fn close_slot(slot: &mut Option<Self>, graph: &IfcExportDocument, read: &IfcSnapshotRead, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let Some(owner) = slot.as_ref() else { return Ok(true); };
        owner.check(graph, read, cx)?;
        if !cx.charge_retirement_retained_item(size_of::<Option<Self>>(), 0, 0)? { return Ok(false); }
        *slot = None; Ok(true)
    }
}

`;
if(s.split(a).length!==2)throw Error("anchor");s=s.replace(a,insert+a);
const next=hash(s),d=join(g,stage);await mkdir(join(d,"objects"),{recursive:true});await writeFile(join(d,"objects",next),s);const u=JSON.stringify([[path,live,old,next]]);await writeFile(join(d,"updates.json"),u);console.log(JSON.stringify({stage,object:next,manifest:hash(u),live,old}));

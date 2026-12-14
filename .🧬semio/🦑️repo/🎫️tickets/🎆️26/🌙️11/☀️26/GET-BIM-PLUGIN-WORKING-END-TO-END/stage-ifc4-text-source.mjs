import {createHash} from "node:crypto";import {mkdir,readFile,writeFile} from "node:fs/promises";import {join} from "node:path";
const g=join(import.meta.dir,"🗑️generated"),stage="hosted-stdio-ifc4-text-source-delta";
const old="31690cb5378416c3bceb2a462efa72803e4d600fe05392a83dc8e0534d2410b8",live="df1d1f2d50f53e9f8aa2edb6e438dadabd99fa8b8ff863291095a454efefcc0e";
const path="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🦀️.rs";
const hash=x=>createHash("sha256").update(x).digest("hex");if(hash(await readFile(path))!==live)throw Error("live preimage changed");
let s=await readFile(join(g,"hosted-stdio-issued-ifc4-row-lending-delta","objects",old),"utf8");if(hash(s)!==old)throw Error("old object changed");
const a="/// 🧾️ The fixed first BCF 2.1 archive member produced by the ordinary XML codec.";
const insert=`/// 🔤️ A top-level IFC4 text field selected from an issued row.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IssuedIfc4TextKind { EntityName, StringArgument, EnumArgument, BinaryArgument }

/// 🧵️ Lends one byte at a time from the same issued graph and operation.
pub struct IssuedIfc4Text {
    graph: usize, source: IfcSourceBinding, revision: [u8; 32],
    operation: semio_framework_job::OperationId, generation: semio_framework_job::Generation,
    parent: usize, row: usize, entity: usize, argument: usize, kind: IssuedIfc4TextKind,
    at: usize, pending: bool,
}
impl IssuedIfc4Text {
    fn check(&self, graph: &IfcExportDocument, read: &IfcSnapshotRead, cx: &semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::ValueError;
        if graph.identity != self.graph || source_binding(read).map_err(ValueError::invariant)? != self.source
            || !read.commit_authority_matches(cx.generation().0, self.revision)
            || cx.operation() != self.operation || cx.generation() != self.generation
            || cx.original_source_parent()?.source_identity()? != self.parent {
            return Err(ValueError::invariant("issued IFC4 text authority changed").into());
        }
        graph.document_for_issued_source(read).map_err(ValueError::invariant)?;
        Ok(())
    }

    fn text<'a>(&self, graph: &'a IfcExportDocument, read: &'a IfcSnapshotRead) -> Result<&'a str, semio_framework_value::ValueError> {
        use semio_framework_value::ValueError;
        let document = graph.document_for_issued_source(read).map_err(ValueError::invariant)?;
        let row = document.instances.get(self.row).ok_or_else(|| ValueError::invariant("issued IFC4 text row changed"))?;
        let (name, args) = row.entities.get(self.entity).ok_or_else(|| ValueError::invariant("issued IFC4 text entity changed"))?;
        match self.kind {
            IssuedIfc4TextKind::EntityName => Ok(name),
            IssuedIfc4TextKind::StringArgument => match args.get(self.argument) { Some(Part21Value::Str(value)) => Ok(value), _ => Err(ValueError::invariant("issued IFC4 string changed")) },
            IssuedIfc4TextKind::EnumArgument => match args.get(self.argument) { Some(Part21Value::Enum(value)) => Ok(value), _ => Err(ValueError::invariant("issued IFC4 enum changed")) },
            IssuedIfc4TextKind::BinaryArgument => match args.get(self.argument) { Some(Part21Value::Binary(value)) => Ok(value), _ => Err(ValueError::invariant("issued IFC4 binary changed")) },
        }
    }

    /// 📖️ Lends the authenticated immutable string for a bounded UTF-8 receiver turn.
    pub fn text_for_issued_source<'a>(&self, graph: &'a IfcExportDocument, read: &'a IfcSnapshotRead, cx: &semio_framework_job::StepContext<'_>) -> Result<&'a str, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        self.check(graph, read, cx)?;
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "issued IFC4 text cancelled").into()); }
        self.text(graph, read).map_err(Into::into)
    }

    /// 🌱️ Admits a cursor for a fixed source path; no text is copied at admission.
    pub fn new(graph: &IfcExportDocument, read: &IfcSnapshotRead, revision: [u8; 32], row: usize, entity: usize, argument: usize, kind: IssuedIfc4TextKind, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<Self>, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "issued IFC4 text cancelled").into()); }
        if graph.schema != Schema::Ifc4 || !read.commit_authority_matches(cx.generation().0, revision) { return Err(ValueError::invariant("issued IFC4 text source unsupported").into()); }
        graph.document_for_issued_source(read).map_err(ValueError::invariant)?;
        let source = source_binding(read).map_err(ValueError::invariant)?;
        let parent = cx.original_source_parent()?.source_identity()?;
        let owner = Self { graph: graph.identity, source, revision, operation: cx.operation(), generation: cx.generation(), parent, row, entity, argument, kind, at: 0, pending: false };
        owner.text(graph, read)?;
        if !cx.charge_retained_item(size_of::<Option<Self>>(), 0, 0)? { return Ok(None); }
        Ok(Some(owner))
    }

    /// 👁️ Lends the current byte until a receiver commits it.
    pub fn prepare(&mut self, graph: &IfcExportDocument, read: &IfcSnapshotRead, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<u8>, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        self.check(graph, read, cx)?;
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "issued IFC4 text cancelled").into()); }
        let text = self.text(graph, read)?;
        if self.at > text.len() { return Err(ValueError::invariant("issued IFC4 text offset changed").into()); }
        if self.at == text.len() { return Ok(None); }
        if !self.pending { if !cx.charge_work_unit() { return Ok(None); } self.pending = true; }
        Ok(Some(text.as_bytes()[self.at]))
    }

    /// ✅️ Commits exactly one receiver-accepted byte.
    pub fn commit(&mut self, graph: &IfcExportDocument, read: &IfcSnapshotRead, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        self.check(graph, read, cx)?;
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "issued IFC4 text cancelled").into()); }
        if !self.pending || self.at >= self.text(graph, read)?.len() { return Err(ValueError::invariant("issued IFC4 text byte absent").into()); }
        if !cx.charge_work_unit() { return Ok(false); }
        self.at += 1; self.pending = false; Ok(true)
    }

    /// ♻️ Returns the fixed frame under the original source authority.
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

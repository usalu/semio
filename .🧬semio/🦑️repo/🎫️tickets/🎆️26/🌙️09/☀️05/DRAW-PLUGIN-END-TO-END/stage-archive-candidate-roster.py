from pathlib import Path
import difflib
import re
import sys

ticket=Path(__file__).parent.resolve()
command=sys.argv[1]
if command!="stage":
    raise ValueError(f"Unknown action {command}")
scope={"Path":Path,"re":re,"staged":{}}
helper=(ticket/"check-staged-draw-graph.py").read_text()
exec(helper[helper.index("def changed_files(patch):"):helper.index("for patch in patches:")],scope)
root=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin").resolve()
document=root/"🗃️document"
source=document/"🗄️document-archive-load/🦀️.rs"
owner=root/"🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs"
entry=document/"🦀️.rs"

def require(text,old,new,path):
    if text.count(old)!=1:
        raise ValueError(f"{path}: missing or duplicate anchor {old[:120]}")
    return text.replace(old,new,1)

candidate=(ticket/"archive-loader-candidate.DRAFT.patch").read_text()
for part in re.split(r"(?m)(?=^--- (?:a/|/dev/null))",candidate):
    if not part: continue
    header=part.splitlines()[0]
    if header==f"--- a/{entry.relative_to(Path.cwd())}":
        continue
    if header=="--- /dev/null":
        part=part.replace("--- /dev/null",part.splitlines()[1].replace("+++ b/","--- a/"),1)
    scope["changed_files"](part)

changes=scope["staged"]
changes[entry]=require(entry.read_text(),
    "pub mod archive_root_visit;",
    'pub mod archive_root_visit;\n#[path = "🧹️candidate-retirement.rs"]\npub mod archive_candidate_retirement;',
    entry)
value=changes[source]
value=require(value,"    pub blob_positions: [usize;5],",'''    pub blob_roster: Option<super::archive_root_visit::ArchiveRootVisit>,
    pub blob_roots_to_close: Option<super::archive_root_index::RootIndex>,
    pub blob_roots_close: semio_framework_value::retained_clone::RetainedCloneClose,''',source)
value=require(value,"            blob_positions: [0;5],",'''            blob_roster: None,
            blob_roots_to_close: None,
            blob_roots_close: Default::default(),''',source)
value=require(value,"&& self.candidate_catalog.is_none() && self.replacement.is_none()","&& self.candidate_catalog.is_none() && self.roster_terminal() && self.replacement.is_none()",source)
value=require(value,"                    && self.candidate_catalog.is_none()\n","                    && self.candidate_catalog.is_none()\n                    && self.blob_roster.is_none()\n                    && self.blob_roots_to_close.is_none()\n                    && self.blob_roots_close.is_empty()\n",source)
a="    pub fn terminal_is_empty(&self) -> bool {\n        self.inputs_are_empty() && self.fault.capacity() == 0"
b='''    /// ♻️ All archive-closure owners have been returned to the original caller.
    pub fn roster_terminal(&self) -> bool {
        self.blob_roster.is_none() && self.blob_roots_to_close.is_none() && self.blob_roots_close.is_empty()
    }

    /// ♻️ Quotes a bounded return or disposal of the original archive roster.
    pub fn roster_retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.blob_roster.is_some() {
            return Ok(RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Option<super::archive_root_index::RootIndex>>()
                + std::mem::size_of::<Option<super::archive_root_visit::ArchiveRootVisit>>(), depth: 1, ..Default::default() });
        }
        self.blob_roots_close.next_owner_demands::<super::archive_root_index::RootIndex>(self.blob_roots_to_close.is_some(), &None, body)
    }

    /// ♻️ Pays the source-bound roster's return and its owned index retirement.
    pub fn retire_roster(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<RetainedCloneProgress, semio_framework_job::OriginalTurnFailure> {
        let grant = cx.retained_grant();
        let body = grant.maximum_copy_bytes;
        let demand = self.roster_retirement_demands(body)?;
        if self.blob_roster.is_some() {
            if cx.retirement_should_yield() || cx.fuel_remaining() == 0 ||
                !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) {
                return Ok(Default::default());
            }
            let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| {
                let roster = self.blob_roster.as_mut().expect("checked retained roster");
                let mut progress = roster.return_roots(&mut self.blob_roots_to_close, effect)?;
                if self.blob_roots_to_close.is_some() {
                    self.blob_roster.take();
                    progress.copied_bytes += std::mem::size_of::<Option<super::archive_root_visit::ArchiveRootVisit>>();
                }
                Ok::<_, ValueError>(progress)
            })? else { return Ok(Default::default()) };
            cx.consume_work(work);
            let progress = result.map_err(|error| semio_framework_job::OriginalTurnFailure::debit_original(error, cx))?;
            cx.consume_retained(progress)?;
            return Ok(progress);
        }
        let before = cx.retained_progress();
        semio_framework_job::close_original_effect_step(cx, demand, |effect| {
            if self.blob_roots_close.is_empty() {
                let turn = self.blob_roots_close.begin_granted(&mut self.blob_roots_to_close, effect);
                semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome {
                    result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default())))
                        .map_err(semio_framework_value::OriginalRetirementFailure::from),
                    work: turn.work,
                })
            } else {
                self.blob_roots_close.step_granted(body, effect)
            }
        })?;
        semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before, cx.retained_progress()).map_err(Into::into)
    }

'''+a
changes[source]=require(value,a,b,source)

value=changes[owner]
a="        if active.candidate.is_some() && (active.terminal_target.is_some() || closing) {"
value=require(value,a,'''        if !active.roster_terminal() && (active.terminal_target.is_some() || closing) {
            return active.roster_retirement_demands(body);
        }
'''+a,owner)
a="        if active.candidate.is_some() {"
value=require(value,a,'''        if !active.roster_terminal() {
            return Ok(PluginLifecycleStep::Progress(cx.with_original_retirement(|cx| active.retire_roster(cx))?));
        }
'''+a,owner)
a="            ActiveDocumentArchiveLoadPhase::PrecommitParent => RetirementDemand { copy_bytes:size_of::<[usize;5]>(), ..item },"
b="            ActiveDocumentArchiveLoadPhase::PrecommitParent => item,"
value=require(value,a,b,owner)
lo=value.index("            ActiveDocumentArchiveLoadPhase::PrecommitParent => {")
hi=value.index("            ActiveDocumentArchiveLoadPhase::InstallParent => {",lo)
value=value[:lo]+'''            ActiveDocumentArchiveLoadPhase::PrecommitParent => {
                use semio_plugin_document_media::{archive_root_index::Root, archive_root_visit::{ArchiveRootFrontier, ArchiveRootObservation, ArchiveRootVisit}};
                if active.paged_parent.is_some() || active.archive.as_ref().is_some_and(|archive| !archive.members.is_empty()) {
                    return Err(missing("archive member blob authority is not declared").into());
                }
                if cx.should_yield() || cx.fuel_remaining()==0 { return Ok(idle()); }
                let frontier = ArchiveRootFrontier {
                    operation: active.operation,
                    parent_generation: stores.store.generation_now(),
                    child_generation: child_composition.child_content_generation,
                };
                if active.blob_roster.is_none() {
                    let bytes = size_of::<Option<ArchiveRootVisit>>();
                    let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| {
                        if effect.grant().maximum_items == 0 || effect.grant().maximum_copy_bytes < bytes ||
                            effect.grant().maximum_depth == 0 || !effect.performed(1)? {
                            return Ok(Default::default());
                        }
                        let source = effect.work_source_turn().ok_or_else(|| ValueError::invariant("original archive roster Source is absent"))?;
                        active.blob_roster = Some(ArchiveRootVisit::new(frontier, source)?);
                        Ok::<_, ValueError>(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })
                    })? else { return Ok(idle()) };
                    cx.consume_work(work);
                    let progress = result.map_err(|error| semio_framework_job::OriginalTurnFailure::debit_original(error, cx))?;
                    cx.consume_retained(progress)?;
                    return Ok(PluginLifecycleStep::Progress(progress));
                }
                let roster = active.blob_roster.as_mut().expect("checked original closure roster");
                if roster.sealed_roots(frontier)?.is_some() { return Ok(idle()); }
                let envelope = active.candidate.as_ref().ok_or_else(|| missing("archive candidate owner is absent"))?;
                let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| roster.step(frontier, 512, effect, |positions| {
                    use semio_plugin_decl_app::ArchiveBlobVisit;
                    Ok(match A::archive_blob_visit(envelope, positions)? {
                        ArchiveBlobVisit::Pending => ArchiveRootObservation::Pending,
                        ArchiveBlobVisit::Root { digest, size, pages } => ArchiveRootObservation::Root(Root { digest, size, pages }),
                        ArchiveBlobVisit::Complete => ArchiveRootObservation::Complete,
                        ArchiveBlobVisit::Unsupported => ArchiveRootObservation::Unsupported,
                    })
                }))? else { return Ok(idle()) };
                cx.consume_work(work);
                let progress = result.map_err(|error| semio_framework_job::OriginalTurnFailure::debit_original(error, cx))?;
                cx.consume_retained(progress)?;
                Ok(PluginLifecycleStep::Progress(progress))
            }
'''+value[hi:]
changes[owner]=value
out=ticket/"archive-candidate-roster.DRAFT.patch"
prefix=Path.cwd()
out.write_text("".join("".join(difflib.unified_diff(
    (path.read_text() if path.exists() else "").splitlines(keepends=True),
    value.splitlines(keepends=True),fromfile=f"a/{path.relative_to(prefix)}",tofile=f"b/{path.relative_to(prefix)}"))
    for path,value in changes.items()))
print(out)

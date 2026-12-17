"""🧳 Move a prepared selection through original native completion custody."""
import json
from pathlib import Path

base=Path(".cache/drfx")
output=Path(".cache/drpc")
previous=json.loads((base/"stage.json").read_bytes())["bases"]
bases={}
files={}

def stage(suffix,changes):
    name,=[name for name in previous if name.endswith(suffix)]
    body=(base/"tree"/name).read_text()
    for before, after in changes:
        assert body.count(before)==1,(name,before)
        body=body.replace(before,after)
    bases[name],files[name]=previous[name],body

point="#[derive(semio_framework_value::RetireOwned)]\npub enum ArtifactToolCompletionValue"
stage("🩺️typed-operation-faults-and-raw-input/🦀️.rs",[
    (point,'''/// 🌳️ One producer-owned selection prepared under an exact native and mounted source cut.
#[derive(semio_framework_value::RetireOwned)]
pub struct ArtifactPreparedTreeRange {
    pub source: protocol::LocalInteractionIdentity,
    pub window_id: String,
    pub activation: u64,
    pub request_id: u64,
    pub expansion_revision: u64,
    pub selection_revision: u64,
    pub domain: String,
    pub selection: protocol::DomainSelection,
}

/// 🧳️ Preserves selection ownership during the job-to-actor handoff before any query bytes are published.
#[derive(semio_framework_value::RetireOwned)]
pub enum ArtifactQueryCompletion {
    Wire(Vec<u8>),
    PreparedTreeRange {
        original: ArtifactPreparedTreeRange,
        operation: u64,
        generation: u64,
    },
}

impl ArtifactQueryCompletion {
    pub fn wire_bytes(&self) -> Option<&[u8]> {
        match self {
            Self::Wire(bytes) => Some(bytes),
            Self::PreparedTreeRange { .. } => None,
        }
    }
}

'''+point),
    ("    QueryResult(Vec<u8>),","    QueryResult(ArtifactQueryCompletion),"),
])
head='''        use semio_framework_value::{RetainedCloneProgress, ValueError};
        cx.original_source_parent()?;
        if *published {
            if source.is_some() { return Err(ValueError::invariant("published query result cannot overwrite its completion").into()); }
            return Ok(true);
        }
        let Some(result) = source.as_ref() else { return Ok(false); };
        if result.is_empty() || result.capacity() > semio_framework_actor::typed_operation_page::TYPED_OPERATION_RESULT_PAGE_BYTES {
            return Err(ValueError::invariant("query result exceeds its bounded completion capacity").into());
        }
'''
stage("🎯️completion-and-owned-context/🦀️.rs",[
    (head,'''        if source.as_ref().is_some_and(|result| result.is_empty() || result.capacity() > semio_framework_actor::typed_operation_page::TYPED_OPERATION_RESULT_PAGE_BYTES) {
            return Err(semio_framework_value::ValueError::invariant("query result exceeds its bounded completion capacity").into());
        }
        self.complete_query_original(source, published, cx, ArtifactQueryCompletion::Wire)
    }

    /// 🧳️ Delivers owned selection targets to the actor without claiming that their query page is ready.
    pub fn complete_prepared_tree_range_original(&self, source: &mut Option<ArtifactPreparedTreeRange>, published: &mut bool, cx: &mut semio_framework_job::StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if source.as_ref().is_some_and(|prepared| prepared.request_id == 0 || prepared.window_id.is_empty() || prepared.domain.is_empty() || prepared.selection.ids.is_empty()) {
            return Err(semio_framework_value::ValueError::invariant("prepared tree range lacks its original scope or targets").into());
        }
        let (operation, generation) = (cx.operation().0, cx.generation().0);
        self.complete_query_original(source, published, cx, |original| ArtifactQueryCompletion::PreparedTreeRange { original, operation, generation })
    }

    fn complete_query_original<T>(&self, source: &mut Option<T>, published: &mut bool, cx: &mut semio_framework_job::StepContext<'_>, output: impl FnOnce(T) -> ArtifactQueryCompletion) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedCloneProgress, ValueError};
        cx.original_source_parent()?;
        if *published {
            if source.is_some() { return Err(ValueError::invariant("published query result cannot overwrite its completion").into()); }
            return Ok(true);
        }
        if source.is_none() { return Ok(false); }
'''),
    ('ArtifactToolCompletionValue::QueryResult(source.take().expect("nonempty bounded query source"))','ArtifactToolCompletionValue::QueryResult(output(source.take().expect("original query source remains funded")))'),
])
stage("🔄️full-operation/📃️mounted/🦀️.rs",[
    ("Some(ArtifactToolCompletionValue::QueryResult(result))=>result.as_slice()", "Some(ArtifactToolCompletionValue::QueryResult(result))=>result.wire_bytes().ok_or_else(||ValueError::invariant(\"mounted query cannot publish a producer-owned candidate\"))?"),
])
stage("📬️publication/📬️typed-operation-unit/🦀️.rs",[
    ("            ArtifactToolCompletionValue::QueryResult(_) => {", """            ArtifactToolCompletionValue::QueryResult(result) => {
                if result.wire_bytes().is_none() {
                    return Err(plugin_sdk_fault("prepared tree range awaits its mounted candidate and paid encoder").into());
                }"""),
])
for name,body in files.items():
    where=output/"tree"/name
    where.parent.mkdir(parents=True,exist_ok=True)
    with where.open("x") as f:
        f.write(body)
with (output/"stage.json").open("x") as f:
    json.dump(dict(version=1,id="draw-prepared-completion-owner",lane="agent",title="Draw Prepared Completion Owner",bases=bases,deletes=[]),f,ensure_ascii=False,indent=2)

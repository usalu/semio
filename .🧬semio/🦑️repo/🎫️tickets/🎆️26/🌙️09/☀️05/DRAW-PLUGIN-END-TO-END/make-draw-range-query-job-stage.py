"""📬 Stage a paid result handoff from the existing retained command runner."""
from hashlib import sha256
import json
from pathlib import Path

root=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command")
output=Path(".cache/drqj")
bases={}
files={}

def stage(name, replacements):
    path=root/name
    original=path.read_bytes()
    body=original.decode()
    for before,after in replacements:
        assert body.count(before)==1, (name,before)
        body=body.replace(before,after)
    assert path.read_bytes()==original
    bases[str(path)],files[path]=sha256(original).hexdigest(),body

point="    Complete(Emit<A::Mutation, A::ConfigMutation, A::DraftMutation>),"
method="    fn checkpoint_byte(&self, _index: usize) -> Option<u8> { None }"
forward="    fn tool_id(&self) -> &'static str { (**self).tool_id() }"
stage("🔖️checkpoint-and-work-contract/🦀️.rs", [
    (point,'''    /// 📬️ An original query result is sealed in the producer and ready for the paid handoff.
    ReadyQueryResult,
'''+point),
    (method,'''    /// 📬️ Attempts to move the sealed original result. A refusal keeps it in this work for the next turn.
    fn publish_query_result(&mut self, _completion: &ArtifactToolCompletion<A>, _cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "retained work has no original query result owner").into())
    }
'''+method),
    (forward,forward+'''
    fn publish_query_result(&mut self, completion: &ArtifactToolCompletion<A>, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        (**self).publish_query_result(completion, cx)
    }'''),
])
point="                    ArtifactCommandWorkStep::CompleteDownload { download, ephemeral } => {"
stage("🧵️retained-command-job/🦀️.rs",[
    (point,'''                    ArtifactCommandWorkStep::ReadyQueryResult => {
                        let completion = self.completion.as_ref().ok_or_else(Self::unadmitted_input)?;
                        if !completion.has_mounted_consumer() {
                            self.fault(crate::admission::static_fault!("interactive-job.command-consumer-absent","retained command completion consumer is absent"));
                            return Ok(None);
                        }
                        if work.publish_query_result(completion, cx)? {
                            self.phase = ArtifactRetainedCommandPhase::Complete;
                        }
                    }
'''+point),
])
for path,body in files.items():
    where=output/"tree"/path
    where.parent.mkdir(parents=True,exist_ok=True)
    with where.open("x") as f:
        f.write(body)
with (output/"stage.json").open("x") as out:
    json.dump(dict(version=1,id="draw-retained-query-job",lane="agent",title="Draw Retained Query Job",bases=bases,deletes=[]),out,ensure_ascii=False,indent=2)

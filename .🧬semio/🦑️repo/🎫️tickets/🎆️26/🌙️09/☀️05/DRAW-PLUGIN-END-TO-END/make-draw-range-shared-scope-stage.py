"""🪪 Share exact local interaction capture between the VCS façade and typed actor turns."""
import hashlib
import json
from pathlib import Path
import sys
import zipfile

base=Path(".cache/drns")
out=Path(".cache/drsh")
previous=json.loads((base/"stage.json").read_bytes())["bases"]
peer_path, = sys.argv[1:]
peer=zipfile.ZipFile(peer_path)
report=json.loads(peer.read("manifest.json"))
cut=dict(report["entries"])
for event in sorted(report["matches"],key=lambda row:row["hlc"]):
    name=event["path"]
    if name not in cut or event["hlc"] > cut[name]["hlc"]:
        cut[name]=event
bases={}
files={}

def stage(suffix,changes):
    name,=[name for name in report["live"] if name.endswith(suffix)]
    assert hashlib.sha256(Path(name).read_bytes()).hexdigest()==report["live"][name]
    digest=cut[name]["sha256"]
    assert cut[name]["operation"]=="put"
    if name in previous:
        assert previous[name]==digest
        root=Path(".cache/drad") if "🕹️ephemeral-interaction/" in name else base
        body=(root/"tree"/name).read_text()
    else:
        source=peer.read(f"peer/{digest}")
        assert hashlib.sha256(source).hexdigest()==digest
        body=source.decode()
    for before, after in changes:
        assert body.count(before)==1,(name,before)
        body=body.replace(before,after)
    bases[name],files[name]=digest,body

point="impl<A: ArtifactApp> LocalInteraction<A> {"
stage("🏪️stores/📥️staging/🧱️components/🦀️.rs",[(point,point+'''
    /// 🪪️ Reads the actual current roots without materializing topology or selection.
    pub fn capture_local_interaction_identity(&mut self, stores: &InstanceStores<A>, app_instance_id: u32) -> Option<protocol::LocalInteractionIdentity> {
        let document_revision = stores.store.content_revision_now();
        let config_revision = stores.config_store.content_revision_now();
        let topology_revision = self.local_interaction_authority.revision(document_revision, config_revision).ok()?;
        Some(protocol::LocalInteractionIdentity {
            app_instance_id,
            generation: stores.interaction_store.generation_now(),
            revision: stores.interaction_store.content_revision_now(),
            document_revision,
            topology_revision,
        })
    }

''')])
stage("🕹️ephemeral-interaction/🦀️.rs",[
    ('''        let document_revision = self.stores.store.content_revision_now();
        let config_revision = self.stores.config_store.content_revision_now();
        let topology_revision = self.interaction.local_interaction_authority.revision(document_revision, config_revision).ok()?;
        Some(protocol::LocalInteractionIdentity {
            app_instance_id,
            generation: self.stores.interaction_store.generation_now(),
            revision: self.stores.interaction_store.content_revision_now(),
            document_revision,
            topology_revision,
        })''','''        self.interaction.capture_local_interaction_identity(&self.stores, app_instance_id)'''),
])
point='''            ArtifactToolCompletionValue::QueryResult(result) => {
                if result.wire_bytes().is_none() {'''
stage("📬️publication/📬️typed-operation-unit/🦀️.rs",[(point,'''            ArtifactToolCompletionValue::QueryResult(result) => {
                use semio_plugin_decl_app::tool_contract::ArtifactQueryCompletion;
                if let ArtifactQueryCompletion::PreparedTreeRange { original: Some(original), operation, generation } = result {
                    let current = self.tools.live_runtime_instance_id.and_then(|instance| self.interaction.capture_local_interaction_identity(self.stores, instance));
                    if (*operation, *generation) != (mounted.operation.operation.0, mounted.operation.generation.0)
                        || current.as_ref() != Some(&original.source)
                        || mounted.meta.view_state.as_ref().and_then(|view| view.window_id.as_deref()) != Some(original.window_id.as_str())
                    {
                        return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.stale"), "prepared selection source changed before actor adoption").into());
                    }
                }
                if result.wire_bytes().is_none() {''')])
for name,body in files.items():
    where=out/"tree"/name
    where.parent.mkdir(parents=True,exist_ok=True)
    with where.open("x") as f:
        f.write(body)
with (out/"stage.json").open("x") as f:
    json.dump(dict(version=1,id="draw-shared-actor-local-scope",lane="agent",title="Draw Shared Actor Local Scope",bases=bases,deletes=[]),f,ensure_ascii=False,indent=2)

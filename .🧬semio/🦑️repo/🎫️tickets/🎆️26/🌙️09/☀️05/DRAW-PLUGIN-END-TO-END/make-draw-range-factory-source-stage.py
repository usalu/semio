"""🔐 Stage exact current interaction authority on the original typed prepare path."""
import hashlib
import json
from pathlib import Path
import sys
import zipfile

plugin=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin")
draw=Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor")
base=Path(".cache/drhfs")
output=Path(".cache/drfa")
previous=json.loads((base/"stage.json").read_bytes())
peer_file, = sys.argv[1:]
peer=zipfile.ZipFile(peer_file)
report=json.loads(peer.read("manifest.json"))
cut=dict(report["entries"])
for event in sorted(report["matches"],key=lambda row:row["hlc"]):
    name=event["path"]
    if name not in cut or event["hlc"] > cut[name]["hlc"]:
        cut[name]=event
edits={}
bases={}

def stage(path, before, after):
    name=str(path)
    assert name in report["live"] and name in cut and cut[name]["operation"]=="put", name
    original=path.read_bytes()
    assert hashlib.sha256(original).hexdigest()==report["live"][name], name
    authoritative=cut[name]["sha256"]
    if name in previous["bases"]:
        assert authoritative==previous["bases"][name], name
        body=(base/"tree"/path).read_text()
    else:
        source=peer.read(f"peer/{authoritative}")
        assert hashlib.sha256(source).hexdigest()==authoritative
        body=source.decode()
    assert body.count(before)==1, (name,before)
    edits[path]=body.replace(before,after)
    bases[name]=authoritative

signature="    fn retained_local_interaction_source(_command: &Self::Command) -> Result<Option<semio_os_kernel::LocalInteractionIdentity>, Fault> {\n        Ok(None)\n    }\n\n"
for name in ("🧩️app/🎛️artifact-app-trait/🦀️.rs","🪟️surface/✏️artifact-editor-trait/🦀️.rs"):
    point="    fn retained_window_transient_target<'a>"
    stage(plugin/"📜️declaration"/name,point,"    /// 🪪️ A retained preparation may require the exact mounted local interaction root.\n"+signature+point)
point="    fn retained_window_transient_target<'a>"
stage(plugin/"📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs",point,"""    fn retained_local_interaction_source(command: &Self::Command) -> Result<Option<semio_os_kernel::LocalInteractionIdentity>, Fault> {
        E::retained_local_interaction_source(command)
    }

"""+point)
point="    fn capture_local_interaction_identity("
stage(plugin/"🧵️instance/🔌️plugin-app-impl/🕹️ephemeral-interaction/🦀️.rs",point,"    pub(crate) fn capture_local_interaction_identity(")
point="        Ok(TypedCommandRoots {"
stage(plugin/"🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs",point,"""        if let Some(observed) = A::retained_local_interaction_source(command)? {
            if observed.app_instance_id != meta.instance_id
                || observed.document_revision != canonical_base_revision
                || self.capture_local_interaction_identity().as_ref() != Some(&observed)
            {
                return Err(plugin_sdk_fault("typed preparation source changed before its original factory could run"));
            }
        }
"""+point)
point="    fn handle(\n        command: &DrawingCommand,"
stage(draw/"🖥️play-app/🦀️.rs",point,"""    fn retained_local_interaction_source(command: &DrawingCommand) -> Result<Option<semio_os_kernel::LocalInteractionIdentity>, Fault> {
        let DrawingCommand::PrepareLayersRange(request) = command else { return Ok(None); };
        range_command::decode_draw_range(range_command::LAYERS_RANGE_PREPARE, &request.arguments)
            .map(|prepare| Some(prepare.authority))
            .map_err(|_| Fault::new(FaultOrigin::App, FaultCode::new("app.command.invalid-args"), "Invalid Draw Layers range arguments"))
    }

"""+point)
for path,body in edits.items():
    where=output/"tree"/path
    where.parent.mkdir(parents=True,exist_ok=True)
    with where.open("x") as f:
        f.write(body)
with (output/"stage.json").open("x") as f:
    json.dump(dict(version=1,id="draw-range-factory-source",lane="agent",title="Draw Range Factory Source",bases=bases,deletes=[]),f,ensure_ascii=False,indent=2)

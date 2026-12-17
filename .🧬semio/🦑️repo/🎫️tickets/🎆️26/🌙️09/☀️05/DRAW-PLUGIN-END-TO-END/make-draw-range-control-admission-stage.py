"""🎛️ Decode the exact original Commit or Retire target on the addressed Draw action path."""
import json
from pathlib import Path

root=Path(".cache/drns")
out=Path(".cache/drct")
manifest=json.loads((root/"stage.json").read_bytes())["bases"]
bases={}
files={}

def stage(suffix,changes):
    name,=[name for name in manifest if name.endswith(suffix)]
    body=(root/"tree"/name).read_text()
    for before, after in changes:
        assert body.count(before)==1,(name,before)
        body=body.replace(before,after)
    bases[name],files[name]=manifest[name],body

point="/// 🌳️ One producer-owned selection"
stage("🩺️typed-operation-faults-and-raw-input/🦀️.rs",[(point,'''/// 🎛️ Scope from the original native action envelope for an already issued actor lease.
pub struct ArtifactTreeRangeControl<'a> {
    pub kind: ArtifactTreeRangeControlKind,
    pub source: protocol::LocalInteractionIdentity,
    pub window_id: &'a str,
    pub activation: u64,
    pub request_id: u64,
    pub expansion_revision: u64,
    pub selection_revision: u64,
    pub lease: std::num::NonZeroU64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArtifactTreeRangeControlKind {
    Commit,
    Retire,
}

'''+point)])
for suffix in ("🎛️artifact-app-trait/🦀️.rs","✏️artifact-editor-trait/🦀️.rs","🖊️editor-app/🦀️.rs"):
    point="    fn retained_window_transient_target<'a>"
    if suffix.startswith("🖊️"):
        code='''    fn retained_tree_range_control<'a>(action: &str, arguments: Option<&'a semio_framework_value::DslValue>) -> Result<Option<semio_plugin_decl_app::tool_contract::ArtifactTreeRangeControl<'a>>, Fault> {
        E::retained_tree_range_control(action, arguments)
    }

'''
    else:
        crate="crate" if suffix.startswith("🎛️") else "semio_plugin_decl_app"
        code=f'''    /// 🎛️ Borrows the exact addressed actor lease for an app-declared range control action.
    fn retained_tree_range_control<'a>(_action: &str, _arguments: Option<&'a semio_framework_value::DslValue>) -> Result<Option<{crate}::tool_contract::ArtifactTreeRangeControl<'a>>, Fault> {{
        Ok(None)
    }}

'''
    stage(suffix,[(point,code+point)])
point="    fn retained_local_interaction_source("
stage("🖥️play-app/🦀️.rs",[(point,'''    fn retained_tree_range_control<'a>(action: &str, arguments: Option<&'a semio_framework_value::DslValue>) -> Result<Option<semio_plugin::ArtifactTreeRangeControl<'a>>, Fault> {
        use range_command::{DrawRangeRequest, LAYERS_RANGE_COMMIT, LAYERS_RANGE_RETIRE, decode_mounted_draw_range};
        use semio_plugin::{ArtifactTreeRangeControl, ArtifactTreeRangeControlKind};
        if !matches!(action, LAYERS_RANGE_COMMIT | LAYERS_RANGE_RETIRE) { return Ok(None); }
        let invalid = || Fault::new(FaultOrigin::App, FaultCode::new("app.command.invalid-args"), "Invalid Draw Layers range control arguments");
        let (window_id, control) = decode_mounted_draw_range(action, arguments.ok_or_else(invalid)?).map_err(|_| invalid())?;
        let (kind, candidate) = match control.request {
            DrawRangeRequest::Commit { candidate } => (ArtifactTreeRangeControlKind::Commit, candidate),
            DrawRangeRequest::Retire { candidate } => (ArtifactTreeRangeControlKind::Retire, candidate),
            DrawRangeRequest::Prepare { .. } => return Err(invalid()),
        };
        let lease = candidate.parse::<std::num::NonZeroU64>().map_err(|_| invalid())?;
        Ok(Some(ArtifactTreeRangeControl {
            kind, source: control.authority, window_id, lease,
            activation: control.scope.activation_generation().map_err(|_| invalid())?,
            request_id: control.request_id,
            expansion_revision: control.scope.expansion_revision,
            selection_revision: control.scope.selection_revision,
        }))
    }

'''+point)])

for name,body in files.items():
    where=out/"tree"/name
    where.parent.mkdir(parents=True,exist_ok=True)
    with where.open("x") as f:
        f.write(body)
with (out/"stage.json").open("x") as f:
    json.dump(dict(version=1,id="draw-range-control-admission",lane="agent",title="Draw Range Control Admission",bases=bases,deletes=[]),f,ensure_ascii=False,indent=2)

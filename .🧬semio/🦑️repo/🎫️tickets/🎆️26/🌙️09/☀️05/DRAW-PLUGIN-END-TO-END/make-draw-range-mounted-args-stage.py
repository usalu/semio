"""🪟 Bound the internal Draw range command to the native addressed window."""
import json
from pathlib import Path

base=Path(".cache/drfx")
output=Path(".cache/drwa")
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

point='''    if !matches!(action, LAYERS_RANGE_PREPARE | LAYERS_RANGE_COMMIT | LAYERS_RANGE_RETIRE) { return Err(DrawRangeCommandError::Action); }
    let [authority, request] = fields(arguments, ["authority", "request"])?;'''
stage("🌳️visible-range/📥️command/🦀️.rs",[(point,'''    let [authority, request] = fields(arguments, ["authority", "request"])?;
    decode_range_parts(action, authority, request)
}

/// 🪟️ The native action envelope injects the authenticated window after decoding original Pack args.
pub fn decode_mounted_draw_range<'a>(action: &str, arguments: &'a DslValue) -> Result<(&'a str, DrawRangeCommand<'a>), DrawRangeCommandError> {
    let [authority, request, window] = fields(arguments, ["authority", "request", "windowId"])?;
    Ok((identity(text(window)?)?, decode_range_parts(action, authority, request)?))
}

fn decode_range_parts<'a>(action: &str, authority: &'a DslValue, request: &'a DslValue) -> Result<DrawRangeCommand<'a>, DrawRangeCommandError> {
    if !matches!(action, LAYERS_RANGE_PREPARE | LAYERS_RANGE_COMMIT | LAYERS_RANGE_RETIRE) { return Err(DrawRangeCommandError::Action); }
'''.rstrip())])
stage("🌳️visible-range/🎮️owned-command/🦀️.rs",[
    ("LAYERS_RANGE_RETIRE, decode_draw_range", "LAYERS_RANGE_RETIRE, decode_mounted_draw_range"),
    ("decode_draw_range(action, arguments).is_ok()", "decode_mounted_draw_range(action, arguments).is_ok()"),
])
for suffix in ("🎛️artifact-app-trait/🦀️.rs","✏️artifact-editor-trait/🦀️.rs","🖊️editor-app/🦀️.rs","🖥️play-app/🦀️.rs"):
    change=[("Result<Option<semio_os_kernel::LocalInteractionIdentity>, Fault>", "Result<Option<(semio_os_kernel::LocalInteractionIdentity, &str)>, Fault>")]
    if suffix.startswith("🖥️"):
        change.extend([
            ("range_command::decode_draw_range(range_command::LAYERS_RANGE_PREPARE, &request.arguments)", "range_command::decode_mounted_draw_range(range_command::LAYERS_RANGE_PREPARE, &request.arguments)"),
            (".map(|prepare| Some(prepare.authority))", ".map(|(window, prepare)| Some((prepare.authority, window)))"),
        ])
    stage(suffix,change)
stage("⌨️typed-command/🦀️.rs",[
    ("if let Some(observed) = A::retained_local_interaction_source(command)? {", "if let Some((observed, window)) = A::retained_local_interaction_source(command)? {"),
    ("if observed.app_instance_id != meta.instance_id", "if view.and_then(|scope| scope.window_id.as_deref()) != Some(window)\n                || observed.app_instance_id != meta.instance_id"),
])
for name,body in files.items():
    where=output/"tree"/name
    where.parent.mkdir(parents=True,exist_ok=True)
    with where.open("x") as f:
        f.write(body)
with (output/"stage.json").open("x") as f:
    json.dump(dict(version=1,id="draw-mounted-range-args",lane="agent",title="Draw Mounted Range Arguments",bases=bases,deletes=[]),f,ensure_ascii=False,indent=2)

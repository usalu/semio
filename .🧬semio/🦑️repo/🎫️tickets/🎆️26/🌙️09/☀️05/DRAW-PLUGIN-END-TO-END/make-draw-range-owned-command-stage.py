"""🌳 Mount the scope-checked, original Draw range command shape in a guarded stage."""
from hashlib import sha256
import json
from pathlib import Path
import sys
import zipfile

editor = Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor")
peer = zipfile.ZipFile(sys.argv[1]) if len(sys.argv) > 1 else None
stage = Path(".cache/drovp" if peer else ".cache/drov")
cut = {}
if peer:
    report = json.loads(peer.read("manifest.json"))
    cut = dict(report["entries"])
    for event in sorted(report["matches"], key=lambda row: row["hlc"]):
        name = event["path"]
        if name not in cut or event["hlc"] > cut[name]["hlc"]:
            cut[name] = event
files = {}
bases = {}

def amend(name, edits):
    path = editor / name
    live = path.read_bytes()
    if peer:
        entry = cut[str(path)]
        assert entry["operation"] == "put" and report["live"][str(path)] == sha256(live).hexdigest()
        base = entry["sha256"]
        original = peer.read(f"peer/{base}")
        assert sha256(original).hexdigest() == base
    else:
        original = live
    text = original.decode()
    for before, after in edits:
        assert text.count(before) == 1, (name, before)
        text = text.replace(before, after)
    assert path.read_bytes() == live
    bases[str(path)], files[path] = sha256(original).hexdigest(), text

amend("🦀️.rs", [
    ("//#region 🔖️Commands", """#[path = "🌳️visible-range/📥️command/🦀️.rs"]
mod range_command;
#[path = "🌳️visible-range/🎮️owned-command/🦀️.rs"]
mod owned_range_command;
use owned_range_command::{commit_layers_range, prepare_layers_range, retire_layers_range};

//#region 🔖️Commands"""),
    ('        "dropOnLayerTree" as "drop-on-layer-tree" => drop_on_layer_tree::DropOnLayerTree,',
     '''        "dropOnLayerTree" as "drop-on-layer-tree" => drop_on_layer_tree::DropOnLayerTree,
        "prepareLayersRange" as "prepare-layers-range" => prepare_layers_range::PrepareLayersRange,
        "commitLayersRange" as "commit-layers-range" => commit_layers_range::CommitLayersRange,
        "retireLayersRange" as "retire-layers-range" => retire_layers_range::RetireLayersRange,'''),
])
amend("🖥️play-app/🦀️.rs", [
    ("        let args = args.as_ref();\n        args_bridge::command_from_action(action, args)",
     """        if let Some(command) = owned_range_command::take_from_action(action, args) {
            return command;
        }
        args_bridge::command_from_action(action, args.as_ref())"""),
    ("        if DRAWING_GESTURE_TOOL_IDS.contains(&command.command_id()) {",
     """        if owned_range_command::arguments(command).is_some() {
            return Err(owned_range_command::retained_route_fault());
        }
        if DRAWING_GESTURE_TOOL_IDS.contains(&command.command_id()) {"""),
])
path=editor / "🌳️visible-range/🎮️owned-command/🦀️.rs"
assert not path.exists()
if peer:
    assert str(path) in report["live"] and cut.get(str(path), {}).get("operation") != "put"
bases[str(path)]=None
files[path]=r'''//! 🎮️ Authenticated Draw Layers range actions own the original argument tree.

use super::{DrawingCommand, DrawingMutation, DrawingSession, DrawingSnapshot};
use super::range_command::{LAYERS_RANGE_COMMIT, LAYERS_RANGE_PREPARE, LAYERS_RANGE_RETIRE, decode_draw_range};
use semio_framework_value::DslValue;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin, NoConfig, NoConfigMutation};

pub(super) fn retained_route_fault() -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new("drawing.layers-range.retained-route"), "Drawing Layers ranges require the original prepared tool route")
}

macro_rules! retained_payload {
    ($module:ident, $payload:ident, $key:literal) => {
        pub(super) mod $module {
            use super::*;

            #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
            #[dsl(keyword = $key)]
            pub struct $payload {
                pub arguments: DslValue,
            }

            pub fn handle(_: &$payload, _: &ArtifactView<'_, DrawingSnapshot>, _: &ConfigView<'_, NoConfig>, _: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
                Err(retained_route_fault())
            }
        }
    };
}

retained_payload!(prepare_layers_range, PrepareLayersRange, "prepare-layers-range");
retained_payload!(commit_layers_range, CommitLayersRange, "commit-layers-range");
retained_payload!(retire_layers_range, RetireLayersRange, "retire-layers-range");

/// 🎫️ Validates fixed headers before transferring the same original command into its typed variant.
pub(super) fn take_from_action(action: &str, original: &mut Option<DslValue>) -> Option<Result<DrawingCommand, Fault>> {
    let build: fn(DslValue) -> DrawingCommand = match action {
        LAYERS_RANGE_PREPARE => |arguments| DrawingCommand::PrepareLayersRange(prepare_layers_range::PrepareLayersRange { arguments }),
        LAYERS_RANGE_COMMIT => |arguments| DrawingCommand::CommitLayersRange(commit_layers_range::CommitLayersRange { arguments }),
        LAYERS_RANGE_RETIRE => |arguments| DrawingCommand::RetireLayersRange(retire_layers_range::RetireLayersRange { arguments }),
        _ => return None,
    };
    if !original.as_ref().is_some_and(|arguments| decode_draw_range(action, arguments).is_ok()) {
        return Some(Err(Fault::new(FaultOrigin::App, FaultCode::new("app.command.invalid-args"), "Invalid Draw Layers range arguments")));
    }
    Some(Ok(build(original.take().expect("validated original is still present"))))
}

/// 🫳️ Borrows the original value for the retained factory's bounded traversal.
pub(super) fn arguments(command: &DrawingCommand) -> Option<&DslValue> {
    match command {
        DrawingCommand::PrepareLayersRange(value) => Some(&value.arguments),
        DrawingCommand::CommitLayersRange(value) => Some(&value.arguments),
        DrawingCommand::RetireLayersRange(value) => Some(&value.arguments),
        _ => None,
    }
}
'''
for path, text in files.items():
    where=stage / "tree" / path
    where.parent.mkdir(parents=True, exist_ok=True)
    with where.open("x") as out:
        out.write(text)
with (stage / "stage.json").open("x") as out:
    json.dump(dict(version=1,id="draw-owned-range-action",lane="agent",title="Draw Owned Range Action",bases=bases,deletes=[]),out,ensure_ascii=False,indent=2)

"""Mounts the semio.ui.point-plot element: contract host, wgpu, React and the raster curves inspector.

`python3 colour-wave2-curves-apply.py --check` only verifies every anchor; without it the edits are written, all or none.
Run from anywhere. Afterwards: offline lock update of the workspace, then build.
"""
import json
import pathlib
import sys

ROOT = next(p for p in pathlib.Path(__file__).resolve().parents if (p / "Cargo.toml").exists() and (p / "🧰️framework").is_dir())
UI = "🧰️framework/🔨️modules/🖱️ui"
W = f"{UI}/🎯️targets/🧊️wgpu"
R = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements"
RASTER = "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor"
CRATE = f"{UI}/🧱️elements/📍️PointPlot/📦️packages/🦀️rust"
ID = "semio_ui_point_plot::POINT_PLOT_EXTENSION_ID"

files = {}
errors = []


def read(path):
    if path not in files:
        files[path] = (ROOT / path).read_text(encoding="utf-8")
    return files[path]


def sub(path, old, new, count=1):
    text = read(path)
    found = text.count(old)
    if found != count:
        errors.append(f"{path}: {found}x instead of {count}x: {old[:90]!r}")
        return
    files[path] = text.replace(old, new)


def after(path, anchor, addition):
    sub(path, anchor, anchor + addition)


def before(path, anchor, addition):
    sub(path, anchor, addition + anchor)


def depend(manifest, *lines):
    after(manifest, "[dependencies]\n", "".join(f"{line}\n" for line in lines if f"\n{line.split(' ')[0]} " not in read(manifest)))


PLOT = "semio-ui-point-plot = { workspace = true }"
created = {
    f"{CRATE}/Cargo.toml": """[package]
workspace = "../../../../../../.."
name = "semio-ui-point-plot"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "semio plot with draggable points: geometry, hit testing and editing law"

[package.metadata.semio]
role = "framework"
id = "ui-point-plot"

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[dev-dependencies]
semio-framework-pixels-adjust = { path = "../../../../../🔲️pixels/🎛️adjust/📦️packages/🦀️rust" }
serde_json = { workspace = true }
""",
    f"{CRATE}/📋️project.json": json.dumps({"name": "@semio-tech/ui-point-plot-rs", "tags": ["scope:framework", "language:rust"]}, indent=2) + "\n",
    f"{CRATE}/package.json": json.dumps({"name": "@semio-tech/ui-point-plot-rs", "private": True}, indent=2) + "\n",
    f"{R}/📍️PointPlotHost/🟦️.tsx": '''/** 📍️ The React host of the `semio.ui.point-plot@1` extension: a drag previews through the node's press lane and commits
 * once; every editing key commits once. */

import { PointPlot, parsePointPlotProps } from "@semio-tech/ui-react";
import type { UiValue } from "@semio-tech/framework";
import type { ReactElement } from "../⚛️react-port/🟦️.ts";
import type { ExtensionHostPropsV1 } from "../🗣️Interpreter/🧩️host-contract/🟦️.ts";
import { shellLabel } from "../🛠️ShellHelpers/🏷️labels/🟦️.tsx";

export function PointPlotHost({ value, nodeId, nodeKey, press }: ExtensionHostPropsV1): ReactElement {
  const props = parsePointPlotProps(value);
  if (!props) return <p role="alert">{shellLabel("ui.common.extensionUnavailable")}</p>;
  return (
    <div data-ui-node-id={nodeId} data-ui-node-key={nodeKey} className="w-full min-w-0">
      <PointPlot
        id={`ui-point-plot-${nodeId}`}
        points={props.points}
        spec={props}
        labels={props.labels}
        height={props.hostContentHeight}
        disabled={props.disabled || !press}
        onDrag={(points) => press?.offer(points as unknown as UiValue)}
        onCommit={(points) => press?.commitExact(points as unknown as UiValue)}
        onCancel={() => press?.abort("blur")}
      />
    </div>
  );
}
''',
}

sub("Cargo.toml", "members = [\n", f'members = [\n    "{CRATE}",\n')
before("Cargo.toml", "semio-ui-contract-values = { path = ", f'semio-ui-point-plot = {{ path = "{CRATE}" }}\n')

RASTER_WORKSPACE = "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml"
before(RASTER_WORKSPACE, "[workspace.dependencies.semio-ui-locale]\n", '[workspace.dependencies.semio-ui-point-plot]\npath = "../../../../../' + CRATE + '"\n\n')

owners = json.loads((ROOT / "📋️build-owners.json").read_text(encoding="utf-8"))
if not any(owner["name"] == "@semio-tech/ui-point-plot-rs" for owner in owners["owners"]):
    anchor = '    {\n      "name": "@semio-tech/ui-tui-widgets-rs",'
    entry = f'    {{\n      "name": "@semio-tech/ui-point-plot-rs",\n      "root": "{CRATE}",\n      "manifest": "{CRATE}/📋️project.json",\n      "packages": []\n    }},\n'
    before("📋️build-owners.json", anchor, entry)

node = f"{UI}/📜️declaration/🧩️ui-graph/🍱️table-cells-and-component-scene-nodes/🦀️.rs"
after(node, """pub struct UiExternalSlotNode {
    pub plugin_id: String,
    pub app_id: String,
    pub body_key: String,
    pub params_json: String,
""", """    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub on_change: Option<ActionDescriptor>,
""")
for path in (
    f"{UI}/📜️declaration/🧩️ui-graph/🎬️scene-actions-and-node-conversions/🦀️.rs",
    f"{UI}/🧪️tests/🔬️targets-wgpu-component-ui-ui-node-wire-format/🦀️.rs",
    f"{UI}/🧪️tests/🔬️targets-wgpu-component-ui-value-round-trip/🦀️.rs",
    f"{UI}/🧪️tests/🔬️targets-wgpu-engine-unit/🎭️scene-host-overlay-body-and-frame-laws/🦀️.rs",
    f"{UI}/🧪️tests/🔬️targets-wgpu-engine-unit/🔬️golden-tree-gaps-introspection-and-widget-measure-laws/🦀️.rs",
    f"{UI}/🧪️tests/🔬️targets-wgpu-mounted-layout-unit/🦀️.rs",
):
    text = read(path)
    total = text.count("UiExternalSlotNode {")
    if total == 0 or "on_change: None, plugin_id" in text:
        errors.append(f"{path}: initializers not as expected")
    files[path] = text.replace("UiExternalSlotNode {", "UiExternalSlotNode { on_change: None,")

reconcile = f"{UI}/🌳️retained/🌳️tree/🔀️reconcile/🎞️media-transport-and-node-from-record/🦀️.rs"
sub(reconcile, "UiExternalSlotNode { plugin_id: surface_plugin_id(surface),", "UiExternalSlotNode { on_change: record_action(record, ui_contract::Trigger::Change, controller), plugin_id: surface_plugin_id(surface),")
after(reconcile, "fn extension_host_status(extension: &str, params_json: &str) -> Option<String> {\n", f"""    if extension == {ID} {{
        return serde_json::from_str::<serde_json::Value>(params_json).ok().and_then(|props| props.get("labels")?.get("plot")?.as_str().map(str::to_string));
    }}
""")
items = f"{UI}/🌳️retained/🌳️tree/🔀️reconcile/🌲️tree-item-nodes/🦀️.rs"
after(items, "        ui_contract::Component::Image(_) => 6,\n", f"        ui_contract::Component::Extension(props) if props.extension.as_str() == {ID} => 8,\n")
depend(f"{UI}/🌳️retained/🌳️tree/📦️packages/🦀️rust/Cargo.toml", PLOT)

after(f"{UI}/🌳️retained/🌳️tree/🍃️nodes/🧩️node-model/🦀️.rs", "    pub scrub_offered: Option<semio_framework_value::DslValue>,\n", "    /// 📍️ What a point plot slot keeps between frames.\n    pub plot: semio_ui_point_plot::PlotState,\n")
depend(f"{UI}/🌳️retained/🌳️tree/🍃️nodes/📦️packages/🦀️rust/Cargo.toml", PLOT)

controls = f"{W}/🔘️controls"
after(f"{controls}/🦀️.rs", 'pub mod stepper;\n', '\n#[path = "../../../🧱️elements/📍️PointPlot/🎯️targets/🧊️wgpu/🦀️.rs"]\npub mod point_plot;\n')
depend(f"{controls}/📦️packages/🦀️rust/Cargo.toml", PLOT, 'serde_json = { workspace = true }')

commit = f"{W}/⚡️events/🧮️control-commit-rules"
before(f"{commit}/🦀️.rs", "// #region events\n", '#[path = "📍️point-plot/🦀️.rs"]\nmod point_plot;\npub use point_plot::{is_point_plot, point_plot_drag, point_plot_focus_entered, point_plot_key, point_plot_press, point_plot_release};\n\n')
after(f"{commit}/🦀️.rs", "        UiNode::NumberStepper(stepper) => Some(&stepper.on_absolute),\n        _ => None,\n".replace("        _ => None,\n", ""), "        UiNode::ExternalSlot(slot) => slot.on_change.as_ref(),\n")
depend(f"{commit}/📦️packages/🦀️rust/Cargo.toml", PLOT)

focus = f"{W}/⚡️events/🧭️event-model-and-focus"
sub(f"{focus}/🦀️.rs", "|| is_keyboard_surface(node)) && node.presence().state", "|| is_keyboard_surface(node) || semio_ui_wgpu_events_commit::is_point_plot(node)) && node.presence().state")
sub(f"{focus}/🦀️.rs", "matches!(previous_node.spec.0, UiNode::Input(_) | UiNode::NumberStepper(_)).then(", "matches!(previous_node.spec.0, UiNode::Input(_) | UiNode::NumberStepper(_) | UiNode::ExternalSlot(_)).then(")
after(f"{focus}/🦀️.rs", "                previous_node.state.slider_readout_click_at = None;\n", "                if previous_node.state.plot.dragging() {\n                    previous_node.state.plot.cancel();\n                }\n")

events = f"{W}/⚡️events"
sub(f"{events}/🦀️.rs", "    number_stepper_can_step, number_stepper_live_value, number_stepper_sign_at,\n", "    number_stepper_can_step, number_stepper_live_value, number_stepper_sign_at,\n    point_plot_drag, point_plot_focus_entered, point_plot_key, point_plot_press, point_plot_release,\n")
dispatch = f"{events}/🖱️accessibility-and-pointer-dispatch/🦀️.rs"
sub(dispatch, """                        node.flags.set(NodeFlags::ACTIVE, false);
                    }
                    tree.mark_dirty(id, NodeFlags::DIRTY_PAINT);
                    if let Some(fired) = cancelled_press""", """                        node.flags.set(NodeFlags::ACTIVE, false);
                        node.state.plot.cancel();
                    }
                    tree.mark_dirty(id, NodeFlags::DIRTY_PAINT);
                    if let Some(fired) = cancelled_press""")
after(dispatch, "                            self.drag_text_pointer(tree, drag, *x, *y);\n                        }\n", "                        if let Some(fired) = point_plot_drag(tree, &self.window_id, pressed, *x, *y) {\n                            self.push_app_command(tree, pressed, fired, &mut commands);\n                        }\n")
after(dispatch, "                            self.begin_text_pointer(tree, id, *x, *y, *modifiers);\n", "                            if let Some(fired) = point_plot_press(tree, &self.window_id, id, *x, *y) {\n                                self.push_app_command(tree, id, fired, &mut commands);\n                            }\n")
after(dispatch, "                        CaptureKind::Press => {\n", "                            if let Some(fired) = point_plot_release(tree, &self.window_id, active_id) {\n                                self.push_app_command(tree, active_id, fired, &mut commands);\n                            }\n")
sub(dispatch, """                if key == "Escape" && self.set_row_reason(tree, None) {
                } else if key == "Escape" {""", """                if let Some((id, fired)) = self.focus.focused.and_then(|id| point_plot_key(tree, &self.window_id, id, key, modifiers.shift).map(|fired| (id, fired))) {
                    if let Some(fired) = fired {
                        self.push_app_command(tree, id, fired, &mut commands);
                    }
                } else if key == "Escape" && self.set_row_reason(tree, None) {
                } else if key == "Escape" {""")
sub(dispatch, "                    commands.push(UiCommand::FocusChanged { window_id: self.window_id.clone(), node: self.focus.focused });\n                } else if self.route_tree_key", "                    if let Some(id) = self.focus.focused {\n                        point_plot_focus_entered(tree, id, modifiers.shift);\n                    }\n                    commands.push(UiCommand::FocusChanged { window_id: self.window_id.clone(), node: self.focus.focused });\n                } else if self.route_tree_key")

paint = f"{W}/🖌️paint"
driver = f"{paint}/🎨️node-painting-with-driver/🦀️.rs"
sub(driver, "paint_component_scene_node_step, paint_external_slot_node_step};", "paint_component_scene_node_step, paint_external_slot_node_step, paint_point_plot_node_step};")
before(driver, "            UiNode::ExternalSlot(slot) => paint_external_slot_node_step(", f"            UiNode::ExternalSlot(slot) if slot.body_key == {ID} => paint_point_plot_node_step(slot, draw, cursor, theme, bounds, presence, &node.state.plot, focus_ring_visible(flags)),\n")
before(f"{paint}/🎨️node-painting-with-driver/🖼️media-and-slot-nodes/🦀️.rs", "/// 🎞️ One step of a native media slot", """/// 📍️ Paints one step of a point plot slot: grid, curve and handles, then the presence overlay.
pub(super) fn paint_point_plot_node_step(
    slot: &semio_ui_declaration::ui::UiExternalSlotNode,
    draw: &mut DrawList,
    cursor: &mut RetainedNodePaintCursor,
    theme: &Theme,
    bounds: Rect,
    presence: &UiPresence,
    state: &semio_ui_point_plot::PlotState,
    focus_visible: bool,
) -> RetainedNodePaintStep {
    let props = (cursor.phase == 0).then(|| semio_ui_wgpu_controls::point_plot::plot_props(&slot.params_json)).flatten();
    let Some(props) = props else { return retained_presence_step(draw, bounds, theme, presence) };
    let result = retained_fixed_output_budgeted(draw, semio_ui_wgpu_controls::point_plot::PAINT_ITEMS, |draw| {
        semio_ui_wgpu_controls::point_plot::paint_point_plot(draw, theme, bounds, &props, state.points(&props.points), state.selected, focus_visible);
    });
    cursor.advance(1);
    if result.is_err() {
        RetainedNodePaintStep::Fault
    } else {
        RetainedNodePaintStep::Pending
    }
}

""")
depend(f"{paint}/📦️packages/🦀️rust/Cargo.toml", PLOT)

layout = f"{W}/📌️mounted_layout"
sub(f"{layout}/🧱️job-state-and-admission/🦀️.rs", "UiNode::ExternalSlot(slot) if slot.body_key == semio_ui_retained_tree::reconcile::MEDIA_TRANSPORT_EXTENSION_ID => LayoutNodeKind::HostContent", f"UiNode::ExternalSlot(slot) if slot.body_key == semio_ui_retained_tree::reconcile::MEDIA_TRANSPORT_EXTENSION_ID || slot.body_key == {ID} => LayoutNodeKind::HostContent")
depend(f"{layout}/📦️packages/🦀️rust/Cargo.toml", PLOT)

access = f"{W}/♿️accessibility/🦀️.rs"
after(access, "    let Some(semio_ui_declaration::ui::UiNode::ExternalSlot(external)) = tree.node(slot).map(|node| &node.spec.0) else { return Vec::new() };\n", f"""    if external.body_key == {ID} {{
        let Some(props) = semio_ui_wgpu_controls::point_plot::plot_props(&external.params_json) else {{ return Vec::new() }};
        let Some(state) = tree.node(slot).map(|node| &node.state.plot) else {{ return Vec::new() }};
        let points = state.points(&props.points);
        return (0..points.len())
            .map(|index| {{
                let mut node = owner.clone();
                node.key = format!("{{}}.point.{{index}}", owner.key);
                node.depth = depth.saturating_add(1);
                node.role = "listitem".to_string();
                node.label = Some(props.name(points, index));
                node.description = (index == 0).then(|| props.instructions.clone());
                node.shortcut = None;
                node.value_text = None;
                node.selected = Some(index == state.selected);
                node.focused = false;
                node.focusable = false;
                node.tabbable = false;
                node.actionable = false;
                node
            }})
            .collect();
    }}
""")
depend(f"{W}/🧭️hosting/📦️packages/🦀️rust/Cargo.toml", PLOT, *([] if "semio-ui-wgpu-controls " in read(f"{W}/🧭️hosting/📦️packages/🦀️rust/Cargo.toml") else ['semio-ui-wgpu-controls = { path = "../../../🔘️controls/📦️packages/🦀️rust" }']))

exports = f"{UI}/🎯️targets/⚛️react/📚️component-exports/🟦️.ts"
before(exports, 'import { Slider, sliderValuesMatch,', 'import { PointPlot, type PointPlotProps } from "@semio-tech/ui/elements/PointPlot";\nimport { parsePointPlotProps, POINT_PLOT_EXTENSION_ID, type PlotPoint } from "@semio-tech/ui/elements/PointPlot/geometry";\n')
after(exports, "export type { ToggleGroupProps, ToggleGroupSingleProps, ToggleGroupMultipleProps, ToggleGroupItemProps, ToggleGroupOrientation, ToggleGroupDirection };\n", "export { PointPlot, parsePointPlotProps, POINT_PLOT_EXTENSION_ID };\nexport type { PointPlotProps, PlotPoint };\n")

sub(f"{R}/🗣️Interpreter/🧩️host-contract/🟦️.ts", 'export type ExtensionHostPropsV1 = { readonly value: unknown; readonly nodeId: string | number; readonly nodeKey: string };', 'export type ExtensionHostPropsV1 = { readonly value: unknown; readonly nodeId: string | number; readonly nodeKey: string; readonly press?: ContinuousGestureLane<UiValue> };')
exports = f"{UI}/🎯️targets/⚛️react/📚️component-exports/🟦️.ts"
before(exports, 'import { Slider, sliderValuesMatch,', 'import { PointPlot, type PointPlotProps } from "@semio-tech/ui/elements/PointPlot";\nimport { parsePointPlotProps, POINT_PLOT_EXTENSION_ID, type PlotPoint } from "@semio-tech/ui/elements/PointPlot/geometry";\n')
after(exports, "export type { ToggleGroupProps, ToggleGroupSingleProps, ToggleGroupMultipleProps, ToggleGroupItemProps, ToggleGroupOrientation, ToggleGroupDirection };\n", "export { PointPlot, parsePointPlotProps, POINT_PLOT_EXTENSION_ID };\nexport type { PointPlotProps, PlotPoint };\n")

sub(f"{R}/🗣️Interpreter/🧩️host-contract/🟦️.ts", 'import type { ComponentSceneHostProps } from "@semio-tech/framework";', 'import type { ComponentSceneHostProps, ContinuousGestureLane, UiValue } from "@semio-tech/framework";')
views = f"{R}/🗣️Interpreter/🔤️display-views/🟦️.tsx"
sub(views, "export function ExtensionView({ record }: { readonly record: UiNodeRecord }) {\n", "export function ExtensionView({ record, context }: { readonly record: UiNodeRecord; readonly context: UiControlContext }) {\n  const press = useContinuousTriggerLane(context, record);\n")
sub(views, "<Host value={component.props} nodeId={record.id} nodeKey={record.key} />", "<Host value={component.props} nodeId={record.id} nodeKey={record.key} press={context.controls.disabled(record) ? undefined : press} />")
sub(views, 'import { resolveControlIconNode } from "../⚡️action-dispatch/🟦️.tsx";', 'import { resolveControlIconNode, useContinuousTriggerLane } from "../⚡️action-dispatch/🟦️.tsx";')
sub(f"{R}/🗣️Interpreter/🧱️node-tree/🟦️.tsx", "return <ExtensionView record={record} />;", "return <ExtensionView record={record} context={controls ?? documentControlContext(context)} />;")
hosts = f"{R}/🪢️ElementHosts/🟦️.ts"
after(hosts, 'import { Paint2dHost } from "../🖌️Paint2dHost/🟦️.tsx";\n', 'import { PointPlotHost } from "../📍️PointPlotHost/🟦️.tsx";\nimport { POINT_PLOT_EXTENSION_ID } from "@semio-tech/ui-react";\n')
before(hosts, "/** 🪢️ Registers every concrete element host", "function pointPlotExtensionHost(extensionId: string): ExtensionHostV1 | undefined {\n  return extensionId === POINT_PLOT_EXTENSION_ID ? (PointPlotHost as ExtensionHostV1) : undefined;\n}\n\n")
after(hosts, "    registerExtensionHostV1(mediaTransportExtensionHost),\n", "    registerExtensionHostV1(pointPlotExtensionHost),\n")
after(f"{UI}/package.json", '    "./elements/PanelTabBar": "./🧱️elements/🧭️PanelTabBar/🟦️.tsx",\n', '    "./elements/PointPlot": "./🧱️elements/📍️PointPlot/🟦️.tsx",\n    "./elements/PointPlot/geometry": "./🧱️elements/📍️PointPlot/📐️geometry/🟦️.ts",\n')
after(f"{UI}/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts", '      "../../../../🧱️elements/🗂️WindowChrome/shared-border.test.tsx",\n', '      "../../../../🧱️elements/📍️PointPlot/🧪️tests/🧩️component/🟦️.tsx",\n')

panel = f"{RASTER}/📌️panels/🔍️inspection/🎛️parameters/🦀️.rs"
sub(panel, "use semio_s_artifact_raster_raster_editor_session::ui_value_number;", "use semio_s_artifact_raster_raster_editor_session::{ui_value_bool, ui_value_number};\nuse semio_ui_point_plot::POINT_PLOT_EXTENSION_ID;")
before(panel, "    /// 📈️ The curve as a list of points:", """    /// 📍️ The curve as draggable points above the numeric rows: a drag previews every step and commits one edit.
    fn plot(&self, points: &[[u8; 2]]) -> UiAssemblyResult<BuiltNode> {
        let pair = |x: u8, y: u8| ui_value_list([ui_value_number(x), ui_value_number(y)]);
        let stated = points.iter().map(|[x, y]| pair(*x, *y)).collect::<UiAssemblyResult<Vec<_>>>()?;
        let labels = ui_value_map([
            ("plot", ui_value_text(self.labels.curve_plot.as_str())?),
            ("point", ui_value_text(self.labels.curve_plot_point.as_str())?),
            ("instructions", ui_value_text(self.labels.curve_plot_instructions.as_str())?),
        ])?;
        let props = ui_value_map([
            ("points", ui_value_list(stated)?),
            ("domain", ui_value_map([("x", pair(0, 255)?), ("y", pair(0, 255)?)])?),
            ("step", ui_value_number(1)),
            ("interpolation", ui_value_text("monotone")?),
            ("minimumPoints", ui_value_number(2)),
            ("maximumPoints", ui_value_number(16)),
            ("disabled", ui_value_bool(!self.enabled)),
            ("hostContentHeight", ui_value_number(224)),
            ("labels", labels),
        ])?;
        let (action, args) = (self.bind)("points", None)?;
        let control = ui::extension(text(POINT_PLOT_EXTENSION_ID)?)
            .props(props)
            .try_id(format!("{}.plot.input", self.prefix))
            .map_err(|_| capacity())?
            .try_label(self.labels.curve_plot.as_str())
            .map_err(|_| capacity())?
            .try_on_with(Trigger::Change, action, args.ok_or_else(capacity)?)
            .map_err(|_| capacity())?
            .try_build()
            .map_err(|_| capacity())?;
        row(&format!("{}.plot", self.prefix), self.labels.curve_plot.as_str(), vec![control])
    }

""")
after(panel, "        let points = curve_points(self.value(\"points\").as_ref());\n", "        if !(self.mixed)(\"points\") {\n            rows.push(self.plot(&points)?);\n        }\n")
depend(f"{RASTER}/📌️panels/📦️packages/🦀️rust/Cargo.toml", PLOT)
after(f"{RASTER}/🗣️terminology/🦀️.rs", '        remove_point: native_en "Remove point {number}", native_de "Punkt {number} entfernen", reuse_en "Remove point {number}", reuse_de "Punkt {number} entfernen";\n', """        curve_plot: native_en "Curve", native_de "Kurve", reuse_en "Curve", reuse_de "Kurve";
        curve_plot_point: native_en "Point {number} of {count}: input {x}, output {y}", native_de "Punkt {number} von {count}: Eingabe {x}, Ausgabe {y}", reuse_en "Point {number} of {count}: input {x}, output {y}", reuse_de "Punkt {number} von {count}: Eingabe {x}, Ausgabe {y}";
        curve_plot_instructions: native_en "Drag points or press on the curve to add one. Arrows move by 1, with Shift by 10. Delete removes, plus adds.", native_de "Punkte ziehen oder auf die Kurve drücken, um einen hinzuzufügen. Pfeiltasten verschieben um 1, mit Umschalt um 10. Entf entfernt, Plus fügt hinzu.", reuse_en "Drag points or press on the curve to add one. Arrows move by 1, with Shift by 10. Delete removes, plus adds.", reuse_de "Punkte ziehen oder auf die Kurve drücken, um einen hinzuzufügen. Pfeiltasten verschieben um 1, mit Umschalt um 10. Entf entfernt, Plus fügt hinzu.";
""")

for path in created:
    if (ROOT / path).exists():
        errors.append(f"{path}: already exists")

if errors:
    print("\n".join(errors))
    sys.exit(1)

events_root = ROOT / events
sizes = sum(len(files.get(str(f.relative_to(ROOT)), f.read_text(encoding="utf-8")).encode()) for f in events_root.rglob("🦀️.rs") if not {"🧪️tests", "🧮️control-commit-rules", "🧭️event-model-and-focus"} & set(f.parts))
own = sum(len(files.get(str(f.relative_to(ROOT)), f.read_text(encoding="utf-8")).encode()) for f in events_root.rglob("🦀️.rs") if "🧪️tests" not in f.parts)
print(f"events sources after the edit: {sizes} bytes in the router crate, {own} with its sub-crates (limit 262144 per crate)")

if "--check" in sys.argv:
    print(f"ok: {len(files)} files to edit, {len(created)} to create")
    sys.exit(0)
for path, text in created.items():
    (ROOT / path).parent.mkdir(parents=True, exist_ok=True)
    (ROOT / path).write_text(text, encoding="utf-8")
for path, text in files.items():
    (ROOT / path).write_text(text, encoding="utf-8")
print(f"applied: {len(files)} files edited, {len(created)} created")

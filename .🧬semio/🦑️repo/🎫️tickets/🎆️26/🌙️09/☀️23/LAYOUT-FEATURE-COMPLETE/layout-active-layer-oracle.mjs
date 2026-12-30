/** 🎯️ Checks neutral authoring targets and the keyboard-select contract. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { createRequire } from "node:module";
import { getByRole } from "@testing-library/dom";
import { JSDOM } from "jsdom";

const { filter, find, first } = createRequire(import.meta.url)("lodash");
const editor = join(process.cwd(), "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor");
const read = path => readFile(join(editor, path), "utf8");
const [rows, journey, shell, bridge, retained, app, canvas, drag, add] = await Promise.all([
  read("🖼️canvas/🧪️tests/🔬️unit/active-layer.json").then(JSON.parse),
  read("🧪️tests/🔬️unit/authoring-layer-journey.json").then(JSON.parse),
  readFile(join(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎚️measure-controls/🟦️.tsx"), "utf8"),
  read("🔀️args-bridge/🦀️.rs"),
  read("🧵️retained-command-factories/🦀️.rs"),
  read("🕹️layout-play-app/🦀️.rs"),
  read("🖼️canvas/🦀️.rs"),
  read("🖼️canvas/🖐️gesture/🦀️.rs"),
  read("🎮️commands/🖼️add-frame/🦀️.rs"),
]);

for (const row of rows) {
  const editable = filter(row.layers, {visible: true, locked: false});
  const [page, id] = row.preference ?? [];
  const preferred = page === row.pageId ? find(editable, {id}) : undefined;
  const target = preferred?.id ?? first(editable)?.id ?? (row.layers.length === 0 ? "layer-1" : null);
  const pinned = find(editable, {id})?.id ?? null;
  assert.equal(target, row.target, row.name);
  assert.equal(pinned, row.pinnedTarget, row.name);
}

for (const [language, word] of [["en","Layer"],["de","Ebene"]]) {
  const { window } = new JSDOM('<label for="layer"></label><select id="layer"></select>');
  window.document.querySelector("label").textContent = journey.labels[language];
  const chooser = getByRole(window.document.body, "combobox", { name: journey.labels[language] });
  for (const [index, id] of ["automatic", "repeated"].entries()) {
    const item = window.document.createElement("option");
    item.value = journey.explicitPrefix + id;
    item.textContent = `${word} ${index + 2} · ${journey.layerName}`;
    chooser.append(item);
  }
  const automatic = window.document.createElement("option");
  automatic.value = journey.automatic;
  automatic.textContent = language === "en" ? "Automatic" : "Automatisch";
  chooser.prepend(automatic);
  const firstLayer = getByRole(chooser, "option", {name: `${word} 2 · ${journey.layerName}`});
  assert.equal(firstLayer.value, "layer:automatic");
  assert.notEqual(firstLayer.value, automatic.value);
  const picked = getByRole(chooser, "option", {name: `${word} 3 · ${journey.layerName}`});
  chooser.value = picked.value;
  assert.equal(chooser.value.slice(journey.explicitPrefix.length), "repeated");
  window.close();
}

assert.ok(shell.includes("...(measure.onChange.args as object | undefined), value: next"));
assert.ok(app.includes("args: Some(DslValue::Object(vec![(\"pageId\".into(), DslValue::String(page.id.clone()))]))"));
assert.ok(bridge.includes("\"setActiveLayer\" => LayoutCommand::SetActiveLayer(decode(action, authoring_layer_args(plain())"));
assert.ok(retained.includes("tool_id: \"setActiveLayer\", lanes: &[ArtifactToolPublicationLane::WindowConfig]"));
assert.ok(retained.includes("filter(|page| page.id == payload.page_id)"));
assert.ok(canvas.includes("preferred.filter(|(page_id, _)| *page_id == page.id.as_str())"));
assert.ok(add.includes("resolve_placement_layer(page, window.authoring_layer())"));
assert.ok(drag.includes("captured_placement_layer(context.page, gesture.draw_layer_id.as_deref())"));
console.log(`${rows.length} independent Lodash authoring cases and bilingual DOM targets passed`);

const require = createRequire(import.meta.url);
const { parse: graphql } = require("graphql");
const { parse: proto } = require("protobufjs");
const Ajv = require("ajv").default;
const blueprint = "🎭️modes/✏️edit/🪟️windows/📐️blueprint";
const preview = "🎭️modes/✏️edit/🪟️windows/👁️preview";
for (const [directory, packageId, records] of [
  [blueprint + "/🎚️config", "semio.layout.windowconfig.v1", {
    LayoutWindowConfig: ["authoringLayerPageId", "authoringLayerId"],
    LayoutWindowConfigPatch: ["authoringLayerPageId", "authoringLayerId"],
  }],
  [blueprint + "/🫧️transient", "semio.layout.windowtransient.v1", { LayoutPointerGesture: ["drawLayerId"] }],
]) {
  const [gql, wire] = await Promise.all([read(directory + "/🧬️schema/🔗️.graphql"), read(directory + "/🧬️schema/🛰️.proto")]);
  const graph = graphql(gql);
  const protobuf = proto(wire).root;
  for (const [record, members] of Object.entries(records)) {
    assert.ok(graph.definitions.some(definition => definition.name?.value === record && members.every(member => definition.fields?.some(field => field.name.value === member))));
    assert.ok(members.every(member => protobuf.lookupType(packageId + "." + record).fields[member]?.type === "string"));
  }
}
const [blueprintSchema, previewSchema, baseline, definition, command] = await Promise.all([
  read(blueprint + "/🎚️config/🧬️schema/🔣️.json").then(JSON.parse),
  read(preview + "/🎚️config/🧬️schema/🔣️.json").then(JSON.parse),
  read(blueprint + "/🎚️config/🧪️tests/🧫️fixtures/🔬️window/🔣️.json").then(JSON.parse),
  read("🧱️create-layout-app/🦀️.rs"),
  read("🦀️.rs"),
]);
const ajv = new Ajv({ strict: false });
const blueprintConfig = ajv.compile(blueprintSchema);
const previewConfig = ajv.compile(previewSchema);
assert.ok(blueprintConfig(baseline.baseConfig));
assert.ok(blueprintConfig(baseline.expectedConfigs["layout-left"]));
assert.ok(previewConfig(baseline.basePreviewConfig));
assert.equal(previewConfig({ ...baseline.basePreviewConfig, authoringLayerPageId: "page-1", authoringLayerId: "layer-7" }), false);
const action = journey.action;
const ids = section => section.split('"').filter((_, index) => index % 2 === 1);
const scope = kind => definition.split(".window_kind_action_refs(").find(row => row.startsWith(kind))?.split("])")[0] ?? "";
assert.ok(ids(scope("LAYOUT_PLAY_WINDOW_BLUEPRINT")).includes(action));
assert.ok(!ids(scope("preview::LAYOUT_PLAY_WINDOW_PREVIEW")).includes(action));
assert.ok(definition.includes('.action_with(layout_internal_action("' + action + '"'));
assert.ok(definition.includes('.action_interactive_job("' + action + '", InteractiveJobClassification::Migrated)'));
assert.ok(command.includes('"' + action + '" as "active-layer" => set_active_page::SetActiveLayer,'));
assert.ok(ids(retained.split("const LAYOUT_RETAINED_TOOL_IDS")[1].split("];")[0]).includes(action));
assert.ok(ids(retained.split('factory: "LayoutRetainedCommandJobFactory"')[1].split("tools: [")[1].split("]")[0]).includes(action));
console.log("GraphQL, protobuf, schema isolation and the exact Blueprint action closure passed");

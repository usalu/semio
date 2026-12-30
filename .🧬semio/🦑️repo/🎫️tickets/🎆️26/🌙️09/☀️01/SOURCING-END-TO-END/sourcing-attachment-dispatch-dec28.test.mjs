import assert from "node:assert/strict";
import { readFileSync as read } from "node:fs";
import test from "node:test";
import commands from "./sourcing-attachment-dispatch-dec28.json" with { type: "json" };

const editor = "✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const source = path => read(`${editor}/${path}`, "utf8");
const manifest = source("📋️manifest/🦀️.rs");
const bridge = source("🦀️.rs");
const retained = source("🧰️retained-commands/🦀️.rs");

for (const { id, wire, lane } of commands) test(`${id} is declared and registered for the owned native dispatch`, () => {
    assert.ok(manifest.includes(`action_interactive_job("${id}", InteractiveJobClassification::Migrated)`), "missing interactive manifest command");
    assert.ok(bridge.includes(`"${id}" as "${wire}"`), "missing typed command variant");
    assert.ok(bridge.includes(`"${id}" =>`), "missing action parser route");
    assert.ok(retained.includes(`tool_id: "${id}", lanes: &[ArtifactToolPublicationLane::${lane}]`), "missing retained publication lane");
});

test("the mounted editor owns accessible file and URL entry, while selected files stay in device storage", () => {
    const body = source("🧩️sourcing-app/🦀️.rs");
    const controls = source("🎭️modes/✏️edit/🪟️windows/🔎️details/📎️attachment-controls/🦀️.rs");
    const chooser = source("🎮️commands/📎️attach-file/🦀️.rs");
    assert.ok(body.includes("attachment_controls::render("));
    assert.ok(controls.includes('Trigger::Activate, "attachFile"'));
    assert.ok(controls.includes('Trigger::Commit, "attachAddress"'));
    assert.ok(chooser.includes('read_as: Some("blob".into())'));
    assert.ok(chooser.includes('import_action: "importAttachment".into()'));
    assert.ok(manifest.includes('action_audience("importAttachment", semio_plugin::CapabilityAudience::Input)'));
});

test("the editor exposes paged representations and removes only the addressed selection", () => {
    const body = source("🧩️sourcing-app/🦀️.rs");
    const fields = source("🎭️modes/✏️edit/🪟️windows/🔎️details/🎛️fields/🦀️.rs");
    assert.ok(fields.includes("DetailsPage::Representations"));
    assert.ok(fields.includes('Trigger::Activate, "activateRepresentation"'));
    assert.ok(fields.includes('Trigger::Activate, "deleteRepresentation"'));
    assert.ok(fields.includes("RepresentationSource::Parametric"));
    assert.ok(body.includes('Trigger::Activate, "deleteImage"'));
});

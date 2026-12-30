import { readFileSync as read } from "node:fs";
import assert from "node:assert/strict";
import { test } from "node:test";

const editor = "✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const source = path => read(`${editor}/${path}`, "utf8");
const fixture = JSON.parse(read(new URL("./sourcing-stock-property.json", import.meta.url), "utf8"));
const typology = JSON.parse(read("✏️s/🔌️plugins/🪵️sourcing/🧩️extensions/🪚️wood-beams/🧬️typology/🔣️.json", "utf8"));
const window = "🎭️modes/✏️edit/🪟️windows/🔎️details/🎛️fields/🦀️.rs";

test("the first property page contains the authored localized choice and reset targets", () => {
    const group = typology.groups[0].id;
    const field = typology.fields.filter(field => field.group === group).slice(0, fixture.pageSize).find(field => field.name === fixture.field);
    assert.deepEqual(field.label, fixture.labels);
    assert.deepEqual(field.options.filter(option => fixture.values.includes(option.id)).map(option => option.id).sort(), fixture.values);
    assert.equal(field.default, undefined);
});

test("the live editor mounts the paged Details fields while the viewer owns its read-only tree", () => {
    const body = source("🧩️sourcing-app/🦀️.rs");
    assert.ok(body.includes("/🔎️details/🎛️fields/🦀️.rs"));
    assert.match(body, /details_fields::render\(/);
    assert.match(body, /details::render\(/);
    const fields = source(window);
    assert.ok(fields.includes(`FIELDS_PER_PAGE: usize = ${fixture.pageSize}`));
    assert.match(fields, /"showDetailsSection"/);
    assert.match(fields, /"changeObjectValue"/);
    assert.match(fields, /"changeObjectAvailability"/);
    assert.match(fields, /object_details_for\(&kind.module_id, &kind.values,/);
    assert.match(fields, /\("value", ""\)/);
    assert.match(fields, /Trigger::Activate/);
    const labels = source("🗣️terminology/🦀️.rs");
    for (const name of ["reset", "section", "not_described"]) assert.match(labels, new RegExp(`\\b${name}: native_en "[^"]+", native_de "[^"]+"`));
});

test("section gestures and property commits route to their distinct funded lanes", () => {
    const definition = source("📋️manifest/🦀️.rs");
    const bridge = source("🦀️.rs");
    const retained = source("🧰️retained-commands/🦀️.rs");
    for (const action of fixture.actions) {
        assert.ok(definition.includes(`action_interactive_job("${action.id}", InteractiveJobClassification::Migrated)`));
        assert.ok(bridge.includes(`"${action.id}" as "${action.wire}"`));
        assert.ok(retained.includes(`tool_id: "${action.id}", lanes: &[ArtifactToolPublicationLane::${action.lane}]`));
    }
});


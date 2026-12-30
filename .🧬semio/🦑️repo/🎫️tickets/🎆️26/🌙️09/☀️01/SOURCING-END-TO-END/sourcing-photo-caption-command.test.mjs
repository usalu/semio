import { readFileSync as read } from "node:fs";
import assert from "node:assert/strict";
import { test } from "node:test";

const editor = "✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const source = path => read(`${editor}/${path}`, "utf8");
const { id, wire, lane, args } = JSON.parse(read(new URL("./sourcing-photo-caption-command.json", import.meta.url), "utf8"));
const contract = source("🧰️retained-commands/🦀️.rs");
const definition = source("📋️manifest/🦀️.rs");
const bridge = source("🦀️.rs");
const body = source("🧩️sourcing-app/🦀️.rs");

test("mounted Details emits the localized caption operation with its addressed photo", () => {
    assert.match(body, /details::BODY_KEY => render_details\(/);
    assert.match(body, /children.extend\(render_photo_caption\(/);
    assert.ok(body.includes(`sourcing_action("${id}", Some(args))`));
    assert.ok(args.slice(0, 2).every(arg => body.includes(`("${arg}", ui_value_text(`)));
    assert.match(body, /try_on_with\(Trigger::Commit, action, args\)/);
    const mirror = "../🧬️schema/💡️inferences/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/🦀️.rs";
    assert.match(source(mirror), /pub use semio_s_artifact_sourcing_curation_commands::editor::sourcing::commands::\{change_image_caption,/);
    const commandOwner = "🎮️commands/📦️packages/🦀️rust/🦀️.rs";
    const mount = source(commandOwner).match(/#\[path = "([^"]+)"\]\s+pub mod change_image_caption;/)?.[1];
    assert.ok(mount, "The shared command owner must mount the addressed caption handler");
    assert.equal(new URL(mount.replaceAll("#", "%23"), new URL(commandOwner, `file:///${editor}/`)).pathname,
      new URL("🎮️commands/💬change-image-caption/🦀️.rs", `file:///${editor}/`).pathname);
    assert.ok(bridge.includes(`"${id}" as "${wire}"`));
    for (const arg of args) assert.ok(bridge.includes(`str_field("${arg}")`));
});

test("photo-caption command can publish through the owned artifact lane", () => {
    assert.ok(definition.includes(`hidden_operation("${id}"`));
    assert.ok(definition.includes(`action_interactive_job("${id}", InteractiveJobClassification::Migrated)`));
    assert.ok(contract.split("const SOURCING_CURATION_BOUNDED_TOOL_IDS:")[1].split("];")[0].includes(`"${id}"`));
    assert.ok(contract.includes(`tool_id: "${id}", lanes: &[ArtifactToolPublicationLane::${lane}]`));
    assert.match(source("🗄️artifact-store-preparation/🦀️.rs"), /SourcingMutation::ChangeImageCaption\(payload\)/);
});

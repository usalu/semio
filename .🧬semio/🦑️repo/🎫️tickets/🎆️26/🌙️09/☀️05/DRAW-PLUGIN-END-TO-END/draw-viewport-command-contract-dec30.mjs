import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
const fixture = JSON.parse(readFileSync(new URL("./draw-viewport-command-contract-dec30.json", import.meta.url), "utf8"));
function accepts(value) {
  const fields = ["cssWidth", "cssHeight", "dpr"];
  return value !== null && typeof value === "object" && !Array.isArray(value) && Object.keys(value).length === fields.length && fields.every(key => typeof value[key] === "number" && Number.isFinite(value[key]) && value[key] > 0);
}
for (const test of fixture.cases) assert.equal(accepts(test.payload), test.accepted);
for (const value of [Infinity, -Infinity, NaN]) assert.equal(accepts({cssWidth:800,cssHeight:600,dpr:value}), false);
console.log(`viewport contract model passed: ${fixture.cases.length} JSON and 3 non-finite cases`);

const base = "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/";
const bounded = readFileSync(base + "🧾️bounded-commands/🦀️.rs", "utf8");
const catalog = readFileSync(base + "🦀️.rs", "utf8");
const manifest = readFileSync(base + "🛂️manifest/🦀️.rs", "utf8");
assert.match(catalog, /"engagementInput" as "engagement-input" => engagement_input::EngagementInput/);
assert.match(bounded, /tool_id: "engagementInput", lanes: &\[semio_plugin::ArtifactToolPublicationLane::WindowTransient\]/);
assert.match(bounded, /DrawingCommand::EngagementInput\(payload\) => [\s\S]*?canvas_window::transient::addressed\(view, session.window_transient\)/);
assert.match(manifest, /action_interactive_job\("engagementInput", semio_plugin::InteractiveJobClassification::Migrated\)/);
console.log("existing engagement input source-route anchors: passed");

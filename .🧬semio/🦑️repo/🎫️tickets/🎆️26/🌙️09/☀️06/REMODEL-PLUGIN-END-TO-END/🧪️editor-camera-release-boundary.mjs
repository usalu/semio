import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve } from "node:path";

const require = createRequire(resolve("package.json"));
const Ajv = require("ajv");
const editor = "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const frames = editor + "/🎭️modes/📷️capture/🪟️windows/🖼️frames";
const [fixture, adapter, window, face] = await Promise.all([
  readFile(frames + "/🧪️tests/🗂️sheet/🔣️run-status.json", "utf8").then(JSON.parse),
  readFile(editor + "/🎛️artifact-editor/🦀️.rs", "utf8"),
  readFile(frames + "/🦀️.rs", "utf8"),
  readFile(editor + "/🔺️face-commands/🦀️.rs", "utf8"),
]);

const validate = new Ajv().compile({
  type: "object",
  required: ["assetId", "streamId", "frameIndex", "axes", "position"],
  properties: {
    assetId: { type: "string", minLength: 1 },
    streamId: { type: "string", minLength: 1 },
    frameIndex: { type: "integer", minimum: 0 },
    axes: { const: ["x", "y", "z"] },
    position: { type: "array", minItems: 3, maxItems: 3, items: { type: "number" } },
  },
});
assert(validate(fixture.restored), JSON.stringify(validate.errors));
assert.match(window, /^pub fn camera_position_measure\(/m);
assert.match(adapter, /camera_position_measure\(doc\.snapshot, &config, view_state\.locale\)/);
assert.match(adapter, /config\.frame_cursor = capture::windows::frames::followed\(/);
assert.match(adapter, /view_state\.window_utility\(None\) == Some\(model::windows::model::MEASURE_TOOL\) && transient\.snapshot\.align_tool\.is_none\(\)/);
assert.match(face, /view\.window_utility\(None\)/);
console.log("The restored photo fixture and both window utility paths satisfy the release boundary.");

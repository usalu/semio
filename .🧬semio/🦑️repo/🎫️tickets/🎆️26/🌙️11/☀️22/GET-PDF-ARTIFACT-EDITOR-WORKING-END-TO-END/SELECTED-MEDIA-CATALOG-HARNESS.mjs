// 🧪 Stages coherent runtime synthetic catalog records without modifying source.
import { readFile } from "node:fs/promises";
const path = "🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🧪️tests/🔬️unit/🎭️fixture-harness/🦀️.rs";
const before = await readFile(path, "utf8");
const anchor = '    for (index, bytes) in [(0, root_descriptor), (1, base_descriptor)] {\n        bundle["packages"][index]["descriptor"]["byteLength"] = bytes.len().into();';
const replacement = '    for (index, bytes) in [(0, root_descriptor), (1, base_descriptor)] {\n        bundle["packages"][index]["executionProtocol"]["appChannelVersion"] = directory::os_spr::CHANNEL_VERSION.into();\n        bundle["packages"][index]["descriptor"]["byteLength"] = bytes.len().into();';
if (before.split(anchor).length !== 2 || !before.includes('"executionProtocol": { "appChannelVersion": directory::os_spr::CHANNEL_VERSION }') || !before.includes('fixture.refresh_profile_generation();')) throw Error("fixture owner anchors changed");
const after = before.replace(anchor, replacement);
export const regeneratedFiles = { [path]: { before, after } };
console.log("validated runtime fixture protocol anchor and dependent generation refresh; no files changed");

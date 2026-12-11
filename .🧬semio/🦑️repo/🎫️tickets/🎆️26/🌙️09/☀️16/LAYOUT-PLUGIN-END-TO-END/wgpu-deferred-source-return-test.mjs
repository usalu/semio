/** 🧪️ Model the paid deferred return and inspect its normal caller boundary. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
const fixture = JSON.parse(readFileSync(new URL("./wgpu-deferred-source-return.json", import.meta.url), "utf8"));
let clipboardCalls = 0, interactionHeld = true;
for (const event of fixture.events) {
  if (event.context === "foreign") assert.equal(event.refused, true);
  else if (event.phase === "live") clipboardCalls++;
  else if (!event.closePending) interactionHeld = false;
  assert.equal(clipboardCalls, event.clipboardCalls);
  assert.equal(interactionHeld, event.interactionHeld);
}
const source = readFileSync(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🛎️frame-actions/🔁️runtime-apply/🦀️.rs"), "utf8");
const arm = source.slice(source.lastIndexOf("Self::ResumeFrameDeferred { interaction, cursor }"));
assert.ok(arm.includes("validate_original_return(cx)"));
assert.ok(arm.includes("returning_original"));
console.log("Deferred source return model and caller boundary passed");

const { parseWgpuDynamicExtensionRecord } = await import(`${process.cwd()}/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧩️dynamic-extension/🟦️.ts`);
import { strict as assert } from "node:assert";
const cases = await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🧲️plugins/📨️command-dispatch/🧪️tests/🧪️store-roster.json").json();
for (const scenario of cases) {
  let valid = false;
  try {
    if (!Array.isArray(scenario.answer.extensions) || scenario.answer.extensions.length > 256) throw Error("invalid roster");
    const records = scenario.answer.extensions.map(parseWgpuDynamicExtensionRecord);
    if (new Set(records.map((record: { extensionId: string }) => record.extensionId)).size !== records.length) throw Error("duplicate owner");
    valid = true;
  } catch {}
  assert.equal(valid, scenario.valid, scenario.name);
}
console.log(`validated ${cases.length} portable Store roster cases`);

const shell = await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🧩️plugins-chat/🦀️.rs").text();
const bridge = await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧰️document-render-plugin-install-and-native-loading/🦀️.rs").text();
const poll = shell.slice(shell.indexOf("pub async fn poll_browser_plugin_reload"), shell.indexOf("fn reload_blocked_owners"));
assert.ok(poll.includes("prepared.is_scoped() || prepared.contains_store(&ids) || observe_store_group"));
const observation = poll.indexOf("accept_browser_store_groups(snapshot.clone())");
const freshMembership = poll.indexOf("self.browser_group_members(&operation, None)");
assert.ok(observation >= 0 && freshMembership > observation);
assert.ok(poll.includes("select2(grant_cancel.cancelled(), semio_renderer_wgpu_program_bridge::read_js_extension_store_roster())"));
assert.ok(poll.includes("PluginState::sync_browser_extension_authority(&roster)"));
const membership = poll.indexOf("self.browser_group_members(");
const publication = poll.indexOf("prepared.commit(&ids)");
assert.ok(membership >= 0 && publication > membership);
const retirement = poll.indexOf("self.preflight_plugin_retirement(&ids.iter().filter(|id| installed.contains(*id))");
assert.ok(retirement >= 0 && publication > retirement);
assert.ok(bridge.includes('JsValue::from_str("timeout")') && bridge.includes('JsValue::from_f64(30_000.0)'));
console.log("verified detached admission protocol source invariants");

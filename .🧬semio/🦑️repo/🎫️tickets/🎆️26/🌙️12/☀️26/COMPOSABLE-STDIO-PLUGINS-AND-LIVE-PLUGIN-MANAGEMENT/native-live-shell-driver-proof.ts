import assert from "node:assert/strict";
const source = await Bun.file(process.argv[2]!).text();
const start = source.indexOf("fn live_native_hub_group_actions_preserve_the_retained_session()");
assert(start >= 0 && source.slice(start - 200, start).includes("#[ignore"));
const body = source.slice(start);
for (const token of ["load_wasm_plugins", ".boot()", "pump_sync_events", "refreshHubPlugins", "native_hub_plugin_roster", "loadPluginGroup", "reloadPluginGroup", "CANCEL_PLUGIN_INSTALL_ACTION", "unloadPluginGroup", "poll_native_plugin_reload", "same_native_identity"]) assert(body.includes(token), token);
assert(body.indexOf('"loadPluginGroup"') < body.indexOf('"reloadPluginGroup"'));
assert(body.indexOf("CANCEL_PLUGIN_INSTALL_ACTION") < body.indexOf('"unloadPluginGroup"'));
console.log("Native live Shell driver source reaches the real action funnel");

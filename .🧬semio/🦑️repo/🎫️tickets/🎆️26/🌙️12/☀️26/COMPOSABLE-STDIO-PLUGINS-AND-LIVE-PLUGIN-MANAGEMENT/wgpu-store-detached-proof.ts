import { strict as assert } from "node:assert";
import { readFile } from "node:fs/promises";
const root=new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/",import.meta.url);
const command=await readFile(new URL("🧲️plugins/📨️command-dispatch/🦀️.rs",root),"utf8");
const pointer=await readFile(new URL("🖐️pointer/⌨️keyboard-and-palette/🔁️deferred-menus/🦀️.rs",root),"utf8");
const component=await readFile(new URL("🧲️plugins/🧬️component/🦀️.rs",root),"utf8");
function order(s:string,...parts:string[]) { let p=0; for(const part of parts){const i=s.indexOf(part,p); assert(i>=0,part); p=i+part.length;} }
assert(component.includes('pub struct BrowserStoreRefresh'));
order(component,'impl Drop for BrowserStoreRefresh','cancel.cancel_now()', 'cancel_js_store_delta("extension-store-refresh")');
const begin=command.slice(command.indexOf('pub fn begin_browser_store_refresh'),command.indexOf('pub fn poll_browser_store_refresh'));
order(begin,'ShellDetached::spawn_waking','read_js_extension_store_roster','prepare_js_store_delta','read_js_extension_store_roster');
const poll=command.slice(command.indexOf('pub fn poll_browser_store_refresh'),command.indexOf('async fn refresh_extension_store_inner'));
order(poll,'answer.take()', 'same_browser_identity', 'partition_plugin_reload', 'resolve_load_order', 'commit_store_delta');
assert(!poll.includes('.await'));
const wasm=pointer.slice(pointer.indexOf('let mut protected = match semio_renderer_wgpu_program_bridge::js_active_store_owners()'));
order(wasm,'browser_store_refresh.take()', 'begin_browser_store_refresh()', 'poll_browser_store_refresh(');
assert(!wasm.includes('refresh_browser_extension_store('));
console.log('detached Store preparation, cancellation and synchronous custody settlement are wired');

const actions=await readFile(new URL("🔀️actions/🎬️shell-actions/🎯️dispatch-action/🧩️plugins-chat/🦀️.rs",root),"utf8");
const group=actions.slice(actions.indexOf('pub(super) async fn framework_plugin_group'),actions.indexOf('fn apply_browser_hub_scope_change'));
order(group,'plan_group_unload', 'preempt_browser_store_refresh()', 'retire_js_plugin_group');
const reload=actions.slice(actions.indexOf('async fn reload_browser_plugins'),actions.indexOf('pub async fn poll_browser_plugin_reload'));
order(reload,'preflight_plugin_retirement(selected)?', 'preempt_browser_store_refresh()', 'ShellDetached::spawn_waking');
console.log('manual group operations preempt automatic Store custody before Worker admission');

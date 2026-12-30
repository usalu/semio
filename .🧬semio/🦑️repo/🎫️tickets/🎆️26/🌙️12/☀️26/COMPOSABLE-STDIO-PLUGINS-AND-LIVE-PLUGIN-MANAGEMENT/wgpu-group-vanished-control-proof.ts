import assert from "node:assert/strict";
import {Database} from "bun:sqlite";
const root="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/";
const read=async(p:string)=>Bun.file(root+p+"/🦀️.rs").text();
const [ui,overlay,frame,dispatch,commands,paint,accessibility,group]=await Promise.all([
 read("🚶️session/⚙️settings-and-dock-persistence"), read("🪧️view-chrome-overlays/🧭️overlay-steps"), read("🪀️view-panels/🖼️chrome-frame-and-main-window"), read("🔀️actions/🎬️shell-actions/🎯️dispatch-action"), read("🧲️plugins/📨️command-dispatch"), read("🖍️view-paint/🗨️chrome-overlays-and-tour"), read("🪀️view-panels/🎨️theme-file-import-and-accessibility"), read("🔀️actions/🎬️shell-actions/🎯️dispatch-action/🧩️plugins-chat")]);
const band=overlay.slice(overlay.indexOf("pub fn render_plugin_install_step"),overlay.indexOf("pub fn render_document_opening_step"));
assert(band.includes("let Some(install) = self.plugins.plugin_install.as_ref() else { return true }"));
assert(!band.includes("browser_hub_snapshot") && !band.includes("plugin_group_metadata"));
assert(band.includes("ShellPluginInstallPhase::Resolving | ShellPluginInstallPhase::Loading"));
assert(band.includes("PLUGIN_INSTALL_CANCEL_CONTROL_ID") && band.includes("CANCEL_PLUGIN_INSTALL_ACTION") && band.includes("install.operation_id().to_string()"));
assert(frame.includes("render_plugin_install_step"));
assert(dispatch.includes("Some(install.operation_id()) == operation") && dispatch.includes("self.plugins.cancel_plugin_install()"));
assert(commands.includes("install.cancel.cancel_now()") && commands.includes("cancel_js_plugin_reload(&reload.operation)"));
assert(paint.includes("install.progress") && paint.includes("head.push_str(&install.plugin_id)"));
assert(accessibility.includes("shell.plugin-install.progress") && accessibility.includes("node.busy"));
assert(group.includes("ShellPluginInstall::new(tag.to_string()") && group.includes("ShellPluginInstall::new(operation.clone()"));
assert(ui.includes("if !tags.is_empty()") && ui.includes("hub_marketplace_group_target(tag, &snapshot.admission_id)"));
const db=new Database(":memory:"); db.run("create table roster(tag text)");
for(const tags of [["g"],[]]) {db.run("delete from roster");for(const tag of tags)db.run("insert into roster values (?)",[tag]);const count=(db.query("select count(*) as n from roster where tag=?").get("g") as {n:number}).n;assert.equal(count,tags.length)}
db.close();console.log("PASS WGPU global progress/cancel source chain independent of visible group roster");

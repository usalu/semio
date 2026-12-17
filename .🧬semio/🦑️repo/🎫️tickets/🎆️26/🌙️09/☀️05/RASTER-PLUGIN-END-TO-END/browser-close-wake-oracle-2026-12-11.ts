import { Database } from "bun:sqlite";
import { strict as assert } from "node:assert";
const root="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/";
const cases=await Bun.file(root+"🧪️tests/🔬️wgpu-renderer-async-boundary/🧭️source-readers-and-frame-input-laws/browser-close-wake.json").json();
const source=await Bun.file(root+"🎯️targets/🧊️wgpu/🌐️browser-worker/🦀️.rs").text();
const expression=source.split("let continue_frame=")[1]?.split(";")[0];
assert.ok(expression?.startsWith("host.runtime.has_pending_icon_svg_preview()||semio_renderer_wgpu_host_winit::os_host::component_surface_close_pending()||semio_renderer_wgpu_ui_engine::retained_ui_engine::ui_document_close_pending()||!host.presenter.awaiting_runtime()&&("));
assert.ok(source.includes("request_frame:continue_frame"));
assert.ok(source.includes("host.presenter.note_pending_input(pending_input);let pending_work=pending_input||semio_renderer_wgpu_host_winit::os_host::component_surface_close_pending()||semio_renderer_wgpu_ui_engine::retained_ui_engine::ui_document_close_pending();"));
assert.ok(source.includes("browser_output_input_turn(&mut self.output_input_turn,pending_work,"));
const sql=new Database(":memory:").query("SELECT (?1 OR ?2 OR ?3 OR (NOT ?4 AND ?5)) AS wake, (?6 OR ?2 OR ?3) AS work");
for(const row of cases){const result=sql.get(+row.icon,+row.close,+row.ui,+row.awaiting,+row.runtime,+row.input) as {wake:number;work:number};assert.equal(Boolean(result.wake),row.continue,row.name);assert.equal(Boolean(result.work),row.pending_work,row.name);}
console.log("Browser close wake SQLite oracle passed",cases.length);

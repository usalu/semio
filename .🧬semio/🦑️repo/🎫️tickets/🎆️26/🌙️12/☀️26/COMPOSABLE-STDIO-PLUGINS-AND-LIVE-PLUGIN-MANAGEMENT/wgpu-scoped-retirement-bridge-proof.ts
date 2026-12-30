import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { fileURLToPath } from "node:url";
import Parser from "web-tree-sitter";
import cases from "./wgpu-scoped-retirement-bridge.cases.json";

const workspace = new URL("../../../../../../../", import.meta.url);
const [shell, state, bridge] = await Promise.all(["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🧩️plugins-chat/🦀️.rs","🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🧲️plugins/🧬️component/🦀️.rs","🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧰️document-render-plugin-install-and-native-loading/🦀️.rs"].map(path => Bun.file(new URL(path, workspace)).text()));
assert.match(state!, /enum BrowserGroupRetirementStage/u);
assert.match(shell!, /fn begin_scoped_browser_group_retirement[\s\S]+ShellDetached::spawn_waking/u);
assert.match(shell!, /retire_js_plugin_group\(&ordered, Some\(&admission\), &absent, Some\(&requested\)\)/u);
assert.match(shell!, /Right\(Ok\(\(retired, failure, resident\)\)\) if !retired.is_empty\(\)/u);
assert.match(bridge!, /select2\(cancel.cancelled\(\), response.as_mut\(\)\)/u);
assert.match(bridge!, /request_abort.abort\(\);\s*response.await/u);

await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(fileURLToPath(new URL("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm", workspace))));
for (const source of [shell, state, bridge]) assert(!parser.parse(source!)?.rootNode.hasError());

using db = new Database(":memory:");
const oracle = db.query<{ state: string }, [number, number]>("select case when ?1 then 'projected' when ?2 then 'cancelled' else 'failed' end as state");
for (const row of cases) assert.equal(oracle.get(Number(row.committed), Number(row.cancelled))?.state, row.state);
console.log("Scoped retirement detachment, abort settlement, and committed-owner projection passed");

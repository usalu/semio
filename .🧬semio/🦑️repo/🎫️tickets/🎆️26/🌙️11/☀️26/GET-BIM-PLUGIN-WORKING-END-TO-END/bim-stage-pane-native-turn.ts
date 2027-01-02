import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import Parser from "web-tree-sitter";

const ticket = import.meta.dirname, generated = join(ticket, "🗑️generated");
const sourcePin = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
const proofPin = "fefd473b488ca2385c08f4198882b92eb1f94ec701dd75f47729ac31aa75f575";
const output = join(generated, "bim-pane-native-turn-reviewed-stage");
const sha = (data: string | Buffer) => Bun.SHA256.hash(data, "hex");
const proof = await readFile(join(generated, "bim-pane-render-proof-stage", "review.json"));
const anchor = await readFile(join(generated, "bim-candidate-source-1625.json"));
assert.equal(sha(proof), proofPin);
assert.equal(sha(anchor), sourcePin);
const root = JSON.parse(anchor.toString()).root;
const plugin = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/";
const kernel = "🧰️framework/🔨️modules/🎠️kernel/";
const changes: { path: string; before: string | null; after: string; source: "object"; stage: "host" }[] = [];
const objects = new Map<string, string>();
await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));

const count = (text: string, snippet: string) => text.split(snippet).length - 1;
function replace(text: string, before: string, after: string, expected = 1) {
  assert.equal(count(text, before), expected, before);
  return text.replaceAll(before, after);
}
function syntax(text: string): string[] {
  const tree = parser.parse(text)!;
  const errors: string[] = [];
  function visit(node: typeof tree.rootNode) {
    if (node.type === "ERROR" || node.isMissing()) errors.push(node.text);
    else if (node.hasError()) for (const child of node.children) visit(child);
  }
  visit(tree.rootNode);
  tree.delete();
  return errors;
}
function add(path: string, before: string | null, source: string) {
  const after = sha(source);
  changes.push({ path, before, after, source: "object", stage: "host" });
  objects.set(after, source);
}
async function edit(path: string, transform: (source: string) => string, pin?: string) {
  const bytes = await readFile(join(root, path)), before = sha(bytes), original = bytes.toString("utf8");
  if (pin) assert.equal(before, pin, path);
  const updated = transform(original);
  assert.notEqual(updated, original, path);
  assert.deepEqual(syntax(updated), syntax(original), path);
  add(path, before, updated);
}

const record = await readFile(join(ticket, "bim-pane-render-native.rs"), "utf8");
assert.deepEqual(syntax(record), []);
add(kernel + "📤️return/pane-render.rs", null, record);
const field = "    pub ui_patch_receipt: Option<ActorUiPatchReceipt>,";
const appendField = field + '\n    #[value(default, skip_serializing_if = "Option::is_none")]\n    pub pane_render_outcome: Option<PaneRenderOutcome>,';
await edit(kernel + "🦀️.rs", s => {
  s = replace(s, field, field + '\n    #[serde(default, skip_serializing_if = "Option::is_none")]' + appendField.slice(field.length));
  s = replace(s, "impl TurnResult {", `#[path = "📤️return/pane-render.rs"]
mod pane_render;
pub use pane_render::{PaneRefreshRequest, PaneRenderOutcome, PaneRenderReceipt, PaneRenderSurface};

impl TurnResult {
    /// 🪟 Verifies that a pane observation agrees with the enclosing turn's completion phase.
    pub fn validate_pane_render_outcome(&self) -> Result<(), &'static str> {
        let Some(outcome) = &self.pane_render_outcome else { return Ok(()) };
        outcome.validate()?;
        match (outcome, &self.status) {
            (PaneRenderOutcome::Pending(_), TurnStatus::MoreWork) => Ok(()),
            (PaneRenderOutcome::Refreshed(_) | PaneRenderOutcome::Unchanged(_) | PaneRenderOutcome::Rejected(_),
                TurnStatus::Idle | TurnStatus::CheckpointReady { .. }) => Ok(()),
            _ => Err("pane-render.invalid-turn-phase"),
        }
    }
`);
  return s;
}, "8d15651c7c4bf10611d2822048cc27c3f3030e566455b6d3256ff252e6c203d8");

const nativeCodec = (shape: string) => `semio_framework_value::native_json_codec!{
#[borrowed_json(protocol="crate::projection::KernelJson")]
${shape}
}
`;
const shapes = record.split(/(?=^#\[derive\(Clone, Debug)/m).slice(1).map(block => block.slice(block.indexOf("#[value("), block.indexOf("\n}\n") + 2)
  .replace('crate = "::semio_framework_value", ', ""));
assert.equal(shapes.length, 4);
await edit(kernel + "📤️return/🔤️json/🎠️kernel/🦀️.rs", s =>
  replace(s, field + "\n}\n}", appendField + "\n}\n}\n" + shapes.map(nativeCodec).join("")),
  "3e2c8df66365e9203af86c5d031c900b4e9636d1a37afddc2a43fb3690e5ac06");

await edit(plugin + "⚛️reactor/🔄️turn/🔚️turn-finish/🦀️.rs", s => replace(s,
  "            result.validate_ui_patch_receipt().map_err(reactor_close_fault)?;",
  "            result.validate_ui_patch_receipt().map_err(reactor_close_fault)?;\n            result.validate_pane_render_outcome().map_err(reactor_close_fault)?;"));
await edit(plugin + "⚛️reactor/🔄️turn/🌀️poll-kernel-turn/🦀️.rs", s => replace(s,
  "lifecycle_receipt, ui_patch_receipt };", "lifecycle_receipt, ui_patch_receipt, pane_render_outcome: None };"));
for (const [path, occurrences] of [
  [plugin + "🖥️host/🎭️guest-runtime/🎛️guest-runtimes-and-test-doubles/🦀️.rs", 1],
  [plugin + "🖥️host/🎭️guest-runtime/🤖️mock-guest-runtime/🦀️.rs", 1],
  [plugin + "🖥️host/🧪️tests/🔬️runtime-metrics-publisher/🦀️.rs", 2],
  [plugin + "🖥️host/🧵️shard/🧪️tests/🔬️unit/💰️grant-budget-frames-and-budget-bridge/🦀️.rs", 3],
] as const) {
  await edit(path, s => {
    assert.equal(count(s, "ui_patch_receipt: None,"), occurrences);
    const changed = s.replace(/^(\s*)ui_patch_receipt: None,/gmu, "$1ui_patch_receipt: None,\n$1pane_render_outcome: None,");
    return occurrences === 3 ? replace(changed, "        ui_patch_receipt: Some(receipt),", "        ui_patch_receipt: Some(receipt),\n        pane_render_outcome: None,") : changed;
  });
}
for (const path of [
  "🧰️framework/🛍️products/💻️os/🔨️modules/🏃️run/🧠️wasmtime-node-host/🦀️.rs",
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/📦️kernel-runtime/🧮️kernel-core/🦀️.rs",
]) {
  await edit(path, s => {
    assert.equal(count(s, "ui_patch_receipt: result.ui_patch_receipt,"), 1);
    return s.replace(/^(\s*)ui_patch_receipt: result.ui_patch_receipt,/mu, "$1ui_patch_receipt: result.ui_patch_receipt,\n$1pane_render_outcome: None,");
  });
}

const encodeImpl = await readFile(join(ticket, "bim-pane-render-native-inline.rs"), "utf8");
const inlineTest = await readFile(join(ticket, "bim-pane-render-native-inline.test.rs"), "utf8");
await edit(plugin + "⚛️reactor/🎟️context/🌉️call/📤️turn-output/🌀️turn-result.rs", s => {
  s = replace(s, "    fn clock() -> Option<u64>", inlineTest + "\n    fn clock() -> Option<u64>");
  assert.equal(count(s, "fn turn<S: Sink>"), 1);
  s = s.replace("fn turn<S: Sink>", encodeImpl + "\nfn turn<S: Sink>");
  return replace(s, '    sink.put(b"}}");\n    Some(())\n}', `    if let Some(value) = &value.pane_render_outcome {
        value.validate().ok()?;
        sink.put(br#","paneRenderOutcome":"#);
        pane_render(sink, value);
    }
    sink.put(b"}}");
    Some(())
}`);
}, "147324512ccad97579140a62f148cde016dade3f14c3b85a567f33679bd2e5f8");

const guest = await readFile(join(ticket, "bim-pane-render-native-guest.rs"), "utf8");
await edit(plugin + "⚛️reactor/🧬️wit-bridge/🪢️bridge/🦀️.rs", s =>
  replace(replace(s, "fn kernel_turn_result_to_wit(", guest + "\nfn kernel_turn_result_to_wit("),
    "        ui_patch_receipt: result.ui_patch_receipt.map(kernel_patch_receipt_to_wit),",
    "        ui_patch_receipt: result.ui_patch_receipt.map(kernel_patch_receipt_to_wit),\n        pane_render_outcome: result.pane_render_outcome.as_ref().map(kernel_pane_render_to_wit),"),
  "e32436357d0636c8dd90c605dcc0d1ea73f4202a339886bb62d5a9b29516a28a");

const native = await readFile(join(ticket, "bim-pane-render-native-host.rs"), "utf8");
await edit(plugin + "🖥️host/🔗️wit-bindings/🦀️.rs", s => replace(s, "instance_lifetime as wit_lifetime, types as wit_types",
  "instance_lifetime as wit_lifetime, pane_render_proof as wit_pane_render, types as wit_types"));
await edit(plugin + "🖥️host/🔗️wit-bindings/🔀️conversion/🦀️.rs", s => s + "\n" + native);
await edit(plugin + "🖥️host/🎭️guest-runtime/🗂️wasmtime-guest-runtime-and-codec-dispatch/🦀️.rs", s => {
  s = replace(s, "use semio_plugin_host_wit::retained_turn_wire as turn_wire;", "use semio_plugin_host_wit::retained_turn_wire as turn_wire;\nuse semio_plugin_host_wit::conversion::wit_pane_render_to_kernel;");
  s = replace(s, "        Ok(TurnResult {\n            retained_receipt,", "        let result = TurnResult {\n            retained_receipt,");
  return replace(s, "            ui_patch_receipt,\n        })", `            ui_patch_receipt,
            pane_render_outcome: wit_turn_result.pane_render_outcome.map(wit_pane_render_to_kernel),
        };
        result.validate_pane_render_outcome().map_err(|reason| TurnFault::Trapped(reason.into()))?;
        Ok(result)`);
});

await mkdir(output);
for (const [pin, bytes] of objects) await writeFile(join(output, pin), bytes, { flag: "wx" });
const review = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", sourcePin, proofPin, changes }, null, 2) + "\n";
await writeFile(join(output, "review.json"), review, { flag: "wx" });
console.log(JSON.stringify({ pin: sha(review), paths: changes.length, proofPin }));

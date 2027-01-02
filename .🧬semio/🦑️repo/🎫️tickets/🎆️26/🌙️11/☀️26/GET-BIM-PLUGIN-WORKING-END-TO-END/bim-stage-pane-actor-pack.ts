import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import Parser from "web-tree-sitter";

const ticket = import.meta.dirname, generated = join(ticket, "🗑️generated");
const sourcePin = "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01";
const nativePin = "2bf7ac5e8115ac964a607dd75f243be3d0fea5a438ec99ea6d213c20ba9fffe1";
const output = join(generated, "bim-pane-actor-pack-reviewed-stage");
const native = join(generated, "bim-pane-native-turn-reviewed-stage");
const sha = (data: string | Buffer) => Bun.SHA256.hash(data, "hex");
const anchor = await readFile(join(generated, "bim-candidate-source-1625.json"));
const handoff = await readFile(join(native, "review.json"));
assert.equal(sha(anchor), sourcePin);
assert.equal(sha(handoff), nativePin);
const root = JSON.parse(anchor.toString()).root;
type Row = { path: string; before: string | null; after: string; source: "object"; stage: "host" };
const prior = new Map<string, Row>((JSON.parse(handoff.toString()).changes as Row[]).map(row => [row.path, row]));
const actor = "🧰️framework/🔨️modules/🎭️actor/";
const kernel = "🧰️framework/🔨️modules/🎠️kernel/";
const os = "🧰️framework/🛍️products/💻️os/🔨️modules/";
const plugin = os + "🔌️plugin/";
const renderer = os + "📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/";
const changes: Row[] = [];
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
async function edit(path: string, transform: (source: string) => string) {
  const previous = prior.get(path);
  const bytes = await readFile(previous ? join(native, previous.after) : join(root, path));
  const before = sha(bytes), original = bytes.toString("utf8");
  if (previous) assert.equal(before, previous.after, path);
  const updated = transform(original);
  assert.notEqual(updated, original, path);
  assert.deepEqual(syntax(updated), syntax(original), path);
  add(path, before, updated);
}

const model = prior.get(kernel + "📤️return/pane-render.rs")!;
const contract = await readFile(join(native, model.after));
assert.equal(sha(contract), model.after);
const moved = replace(contract.toString(), "use crate::{ActorInstanceLifetime, ActorUiPatchReceipt};", "use super::{ActorInstanceLifetime, ActorUiPatchReceipt};");
const codec = await readFile(join(ticket, "bim-pane-render-pack.rs"), "utf8") + '\n#[cfg(test)]\n#[path = "pane-render-pack.test.rs"]\nmod tests;\n';
const test = await readFile(join(ticket, "bim-pane-render-pack.test.rs"), "utf8");
const schema = await readFile(join(ticket, "bim-pane-render-pack.schema.json"), "utf8");
assert.deepEqual(syntax(moved), []);
assert.deepEqual(syntax(codec), []);
assert.deepEqual(syntax(test), []);
assert.equal(JSON.parse(schema).shardTurnTag, 9);
add(actor + "🚪️lifetime/pane-render.rs", null, moved);
add(actor + "🚪️lifetime/pane-render-pack.rs", null, codec);
add(actor + "🚪️lifetime/pane-render-pack.test.rs", null, test);
add(actor + "🚪️lifetime/pane-render-pack.schema.json", null, schema);
await edit(actor + "🚪️lifetime/🦀️.rs", s => `#[path = "pane-render.rs"] mod pane_render;
#[path = "pane-render-pack.rs"] mod pane_render_pack;
pub use pane_render::{PaneRefreshRequest, PaneRenderOutcome, PaneRenderReceipt, PaneRenderSurface};
pub use pane_render_pack::{pack_pane_render_outcome, unpack_pane_render_outcome};

` + s);
await edit(kernel + "🦀️.rs", s => replace(s, `#[path = "📤️return/pane-render.rs"]
mod pane_render;
pub use pane_render::{PaneRefreshRequest, PaneRenderOutcome, PaneRenderReceipt, PaneRenderSurface};`,
  "pub use semio_framework_actor::instance_lifetime::{PaneRefreshRequest, PaneRenderOutcome, PaneRenderReceipt, PaneRenderSurface};"));
await edit(actor + "🧵️pack/🦀️.rs", s => replace(replace(s,
  "    InvalidUiPatchReceipt(&'static str),", "    InvalidUiPatchReceipt(&'static str),\n    InvalidPaneRenderOutcome(&'static str),"),
  '            Self::InvalidUiPatchReceipt(reason) => write!(formatter, "pack: invalid issued UI patch receipt: {reason}"),',
  '            Self::InvalidUiPatchReceipt(reason) => write!(formatter, "pack: invalid issued UI patch receipt: {reason}"),\n            Self::InvalidPaneRenderOutcome(reason) => write!(formatter, "pack: invalid pane render outcome: {reason}"),'));

const turnPath = actor + "📖️vocabulary/📬️turn-result-and-mailbox/🦀️.rs";
await edit(turnPath, s => {
  s = replace(s, "    pub ui_patch_receipt: Option<instance_lifetime::ActorUiPatchReceipt>,", `    pub ui_patch_receipt: Option<instance_lifetime::ActorUiPatchReceipt>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub pane_render_outcome: Option<instance_lifetime::PaneRenderOutcome>,`);
  s = replace(s, "impl TurnResult {", `impl TurnResult {
    /// 🪟 Verifies the phase and exact authority before binary transport.
    pub fn validate_pane_render_outcome(&self) -> Result<(), semio_framework_actor_pack::PackError> {
        use instance_lifetime::PaneRenderOutcome;
        use semio_framework_actor_pack::PackError;
        let Some(outcome) = &self.pane_render_outcome else { return Ok(()) };
        outcome.validate().map_err(PackError::InvalidPaneRenderOutcome)?;
        match (outcome, &self.status) {
            (PaneRenderOutcome::Pending(_), TurnStatus::MoreWork) => Ok(()),
            (PaneRenderOutcome::Refreshed(_) | PaneRenderOutcome::Unchanged(_) | PaneRenderOutcome::Rejected(_),
                TurnStatus::Idle | TurnStatus::CheckpointReady { .. }) => Ok(()),
            _ => Err(PackError::InvalidPaneRenderOutcome("invalid turn phase")),
        }
    }

`);
  s = replace(s, "        let mut receipt = [0; instance_lifetime::ACTOR_INSTANCE_LIFECYCLE_MAXIMUM_BYTES];",
    "        self.validate_pane_render_outcome()?;\n        let mut receipt = [0; instance_lifetime::ACTOR_INSTANCE_LIFECYCLE_MAXIMUM_BYTES];");
  s = replace(s, "        semio_framework_actor_pack::write_bytes(out, &patch_receipt[..patch_length]).await;",
    "        semio_framework_actor_pack::write_bytes(out, &patch_receipt[..patch_length]).await;\n        instance_lifetime::pack_pane_render_outcome(self.pane_render_outcome.as_ref(), out).await?;");
  s = replace(s, "            ui_patch_receipt: Self::read_ui_patch_receipt(bytes, pos).await?,",
    "            ui_patch_receipt: Self::read_ui_patch_receipt(bytes, pos).await?,\n            pane_render_outcome: instance_lifetime::unpack_pane_render_outcome(bytes, pos).await?,");
  return replace(s,
    "usize::from(!result.ui_patches.is_empty())).map_err(semio_framework_actor_pack::PackError::InvalidUiPatchReceipt)?;\n        Ok(result)",
    "usize::from(!result.ui_patches.is_empty())).map_err(semio_framework_actor_pack::PackError::InvalidUiPatchReceipt)?;\n        result.validate_pane_render_outcome()?;\n        Ok(result)");
});

const shard = plugin + "🖥️host/🧵️shard/";
await edit(shard + "📊️shard-outcome-and-loop-state/🦀️.rs", s => {
  s = replace(s, "use super::*;", "use super::*;\n\nconst SHARD_PANE_TURN_TAG: u8 = 9;");
  s = replace(s, "        if let Self::Turn { result, .. } = self {", "        if let Self::Turn { result, .. } = self {\n            result.validate_pane_render_outcome()?;");
  s = replace(s, "            Self::Turn { actor, result, jobs } => {\n                semio_framework_actor::pack::write_u8(out, 0).await;",
    "            Self::Turn { actor, result, jobs } => {\n                semio_framework_actor::pack::write_u8(out, SHARD_PANE_TURN_TAG).await;");
  return replace(s, "            0 => {\n                let result = semio_framework_actor::TurnResult::pack_decode(bytes, pos).await?;",
    "            SHARD_PANE_TURN_TAG => {\n                let result = semio_framework_actor::TurnResult::pack_decode(bytes, pos).await?;");
});
await edit(shard + "📨️shard-frame-and-budget-bridge/🦀️.rs", s => {
  s = replace(s, "if let Err(reason) = result.validate_ui_patch_receipt() {", "if let Err(reason) = result.validate_ui_patch_receipt().and_then(|_| result.validate_pane_render_outcome()) {");
  return replace(s, "        ui_patch_receipt: result.ui_patch_receipt,", "        ui_patch_receipt: result.ui_patch_receipt,\n        pane_render_outcome: result.pane_render_outcome,");
});
for (const path of [
  os + "🏃️run/🧠️wasmtime-node-host/🦀️.rs",
  renderer + "🧊️renderer/📦️kernel-runtime/🧮️kernel-core/🦀️.rs",
]) {
  await edit(path, s => replace(s, "pane_render_outcome: None,", "pane_render_outcome: result.pane_render_outcome,"));
}

const old = (s: string) => s.replace(/^(\s*)ui_patch_receipt: None,\s*$/gmu, "$1ui_patch_receipt: None,\n$1pane_render_outcome: None,");
for (const path of [
  actor + "🧪️tests/🔬️unit/🦀️.rs",
  actor + "🎠️activation-reservation/🧪️tests/🎠️activation-reservation/🦀️.rs",
]) await edit(path, old);
for (const path of [
  actor + "🧪️tests/🎟️retained-turn/🦀️.rs",
  actor + "🎟️retained-turn/🫴️receiving/🧪️tests/📬️public/🦀️.rs",
  shard + "🪪️identity/🧪️tests/🦀️.rs",
  renderer + "🏊️kernel-pool/🎟️actor-source/🦀️.rs",
]) await edit(path, s => replace(s, "ui_patch_receipt:None,next_wake:None", "ui_patch_receipt:None,pane_render_outcome:None,next_wake:None"));
await edit(actor + "🚪️lifetime/🧪️tests/🔬️unit/🦀️.rs", s => replace(s, "ui_patch_receipt: None, next_wake: None", "ui_patch_receipt: None, pane_render_outcome: None, next_wake: None"));
await edit(actor + "🚪️lifetime/🩹️patch/🧪️tests/🩹️patch/🦀️.rs", s => replace(s, "            ui_patch_receipt: Some(receipt),", "            ui_patch_receipt: Some(receipt),\n            pane_render_outcome: None,"));
await edit(shard + "🧪️tests/🔬️unit/🔄️shard-frame-round-trips/🦀️.rs", s => replace(s,
  "                    patch_sequence: 1,\n                }),\n                next_wake:",
  "                    patch_sequence: 1,\n                }),\n                pane_render_outcome: None,\n                next_wake:"));

await mkdir(output);
for (const [hash, content] of objects) await writeFile(join(output, hash), content, { flag: "wx" });
const review = JSON.stringify({ schema: "semio.bim.source-layer-review/v1", sourcePin, nativePin, replacedStandaloneObject: model.path, changes }, null, 2) + "\n";
await writeFile(join(output, "review.json"), review, { flag: "wx" });
console.log(JSON.stringify({ pin: sha(review), paths: changes.length, nativePin }));

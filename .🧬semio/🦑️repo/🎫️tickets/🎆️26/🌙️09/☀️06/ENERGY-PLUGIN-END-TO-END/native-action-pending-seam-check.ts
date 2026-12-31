import { strict as assert } from "node:assert";
import { applyPatch, parsePatch } from "diff";
import Parser from "web-tree-sitter";
import { fileURLToPath } from "node:url";
const patch = parsePatch(await Bun.file(new URL("./native-action-pending-seam.patch",import.meta.url)).text());
assert.equal(patch.length,1);
const path = patch[0].oldFileName!.replace(/^a\//,"");
const before = await Bun.file(path).text();
const after = applyPatch(before,patch[0],{fuzzFactor:0});
assert.notEqual(after,false);
await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));
for (const source of [after as string,await Bun.file(new URL("./native-action-pending-seam-law.rs",import.meta.url)).text()]) assert.equal(parser.parse(source).rootNode.hasError(),false);
const inner = await Bun.file("🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🧳️original/🦀️.rs").text();
const exports = await Bun.file("🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/📦️packages/🦀️rust/🦀️.rs").text();
for (const method of ["advance_pending","pending_own_request","pending_own_action","pending_nested_action","recover_pending_own","recover_pending_nested"]) {
 assert.ok(inner.includes(`pub fn ${method}(`),method);
 assert.ok((after as string).includes(`inner.${method}(`),method);
}
assert.ok(exports.includes("pub use semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl;"));
const protocol = await Bun.file("🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🧬️protocol/📦️packages/🦀️rust/🦀️.rs").text();
for (const anchor of ["if self.effect.transfer_ready(){return Ok(NativeReceivingEffectState::Ready{work:0})}","Ok(NativeReceivingEffectState::Pending{work})|Ok(NativeReceivingEffectState::Ready{work})=>crate::RetainedWorkPoll::Pending{work}","pub fn transfer_result<","self.effect.phase()!=semio_framework_value_native_decoding::native_decoding::NativeReceivingEffectPhase::Empty"]) assert.ok(protocol.includes(anchor),anchor);
console.log("PASS exact patch application, Rust grammar, forwarding, type re-export and retained Ready obstacle; no typecheck");

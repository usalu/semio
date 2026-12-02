import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {stripWasmDebugSectionsV1 as strip} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🪶️strip-debug/🟦️.ts";
const root = new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🪶️strip-debug/🧪️tests/fixtures.json", import.meta.url);
for (const fixture of JSON.parse(readFileSync(root, "utf8"))) {
  const input = new Uint8Array(Buffer.from(fixture.input, "hex")), output = strip(input);
  assert.equal(Buffer.from(output).toString("hex"), fixture.output);
  assert.equal(output === input, fixture.unchanged);
}
const executable = Buffer.from("0061736d010000000105016000017f03020100070501016600000a06010400412a0b000d0b2e64656275675f696e666f00", "hex");
const result = strip(executable), module = new WebAssembly.Module(result);
assert.equal(WebAssembly.Module.customSections(new WebAssembly.Module(executable), ".debug_info").length, 1);
assert.equal(WebAssembly.Module.customSections(module, ".debug_info").length, 0);
assert.equal(new WebAssembly.Instance(module).exports.f(), 42);
const clean = new Uint8Array(result), storage = new Uint8Array(clean.length + 2);
storage.set(clean, 1);
const view = storage.subarray(1, -1);
assert.equal(strip(view), view);
console.log("4 binary fixtures, no-copy view, and WebAssembly engine oracle passed");

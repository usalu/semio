import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { runInNewContext } from "node:vm";
import ts from "typescript";

const path = new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/⌨️keyboard/🟦️.ts", import.meta.url);
const source = ts.createSourceFile("keyboard.ts", await readFile(path, "utf8"), ts.ScriptTarget.Latest, true);
const declaration = source.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === "createNudgeBurstV1");
assert.ok(declaration);
const { outputText } = ts.transpileModule(declaration.getText(source).replace(/^export /, ""), { compilerOptions: { target: ts.ScriptTarget.ES2022 } });
const clock = new Map();
const send = [];
let timer = 0;
const create = runInNewContext(outputText + "\ncreateNudgeBurstV1", {
  NUDGE_BURST_MS: 300,
  setTimeout: (callback, ms) => { assert.equal(ms, 300); clock.set(++timer, callback); return timer; },
  clearTimeout: id => clock.delete(id),
});
const burst = create((target, delta) => send.push([target, Array.from(delta)]));
burst.add("editable-shape", [1, 0, 0]);
assert.equal(clock.size, 1);
burst.cancel();
assert.equal(clock.size, 0);
burst.flush();
assert.deepEqual(send, []);
burst.add("editable-shape", [0, 2, 0]);
burst.add("editable-shape", [0, 3, 0]);
assert.equal(clock.size, 1);
for (const flush of clock.values()) flush();
assert.deepEqual(send, [["editable-shape", [0, 5, 0]]]);
console.log("Cancelling clears the edit and its timer; the next edit still batches and commits once.");

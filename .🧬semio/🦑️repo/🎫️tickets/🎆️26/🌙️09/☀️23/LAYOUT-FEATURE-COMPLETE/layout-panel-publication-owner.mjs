/** 🪟️ Checks that both shell refresh paths publish panels with their session owner and body list. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import ts from "typescript";

const root = process.argv[2] ?? process.cwd();
const shell = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost";
const cases = [
  ["🔁️contributions-refresh/🟦️.ts", "layoutSeedKey"],
  ["🛫️spawned-session/🔶️document-services/🟦️.ts", "spawnedSeed"],
];
let failures = 0;
for (const [path, owner] of cases) {
  const file = join(root, shell, path);
  const source = ts.createSourceFile(file, await readFile(file, "utf8"), ts.ScriptTarget.Latest, true);
  const matching = [];
  const visit = node => {
    if (ts.isCallExpression(node) && node.expression.getText() === "publishPanelBodiesV1") matching.push(node);
    ts.forEachChild(node, visit);
  };
  visit(source);
  assert.equal(matching.length, 1, path);
  const [{ arguments: args }] = matching;
  if (args.length !== 3 || args[1].getText() !== owner) {
    console.error(`${path} does not pass its session owner ${owner} before the panel bodies.`);
    failures++;
  }
}
assert.equal(failures, 0);
console.log("Primary and spawned refreshes pass their session owner before the panel bodies.");

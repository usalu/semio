import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { UiDocumentStore, emitIntent } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📃️UiDocumentStore/🟦️.tsx";

const source = readFileSync(process.argv[2]!, "utf8");
const store = new UiDocumentStore("pdf-accessibility-test" as ConstructorParameters<typeof UiDocumentStore>[0]);
const cases = [
  ["pdf-accessibility-title", "set-info-field", "title", "Accessible résumé"],
  ["pdf-accessibility-language", "set-language", undefined, "de-DE"],
  ["figure-alternative", "set-alt-text", "figure", "Ein roter Kreis"],
] as const;
for (const [key, action, object, value] of cases) {
  const declaration = source.split("\n").find(line => line.includes("input_row(") && line.includes('"' + action + '"'));
  assert.ok(declaration?.includes('("field", "text")'), action);
  const args = { ...(object === undefined ? {} : { object }), field: "text" };
  const record = {
    id: 8,
    key,
    component: { type: "input", kind: "text", value: "", commit: "blur" },
    bindings: [{ trigger: "commit", action, args, capability: null }],
  } as unknown as Parameters<typeof emitIntent>[1];
  const intent = emitIntent(store, record, "commit", value);
  assert.ok(intent, action);
  assert.equal(intent.nodeKey, key);
  assert.equal(intent.action, action);
  assert.deepEqual(intent.args, args);
  assert.equal(intent.input, value);
  assert.equal(emitIntent(store, record, "activate", value), undefined);
}
console.log("Actual UiDocumentStore intent construction preserved three PDF field bindings and committed text inputs");

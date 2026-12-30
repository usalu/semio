import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import patch from "fast-json-patch";

const root = new URL("../../../../../../../", import.meta.url);
const owner = new URL("✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/", root);
const tender = new URL("✏️s/🔌️plugins/📑️tender/", root);
const { validateDocument } = await import(new URL("🧬️schema/✅️validation/🟦️.ts", owner));
const { layoutArtifactFromNativeJson } = await import(new URL("🚪️io/📝️text/📸️snapshot/🪪️native-json/🟦️.ts", owner));
const { layout } = await import(new URL("formats/pages.ts", tender));
const read = async url => JSON.parse(await readFile(url, "utf8"));
const law = await read(new URL("🚪️io/🔀️interchange/🧪️fixtures/standalone-json.json", owner));
const { document } = await read(new URL("🧪️tests/cases.json", tender));
const original = layout(document, false);
const edits = {
  keep: [],
  "remove-story-target": [{ op: "replace", path: "/pages/0/frames/0/storyId", value: law.missingStory }],
  "document-drawing": [{ op: "add", path: "/backgroundDrawing", value: law.drawing }],
  "page-drawing": [{ op: "add", path: "/pages/0/backgroundDrawing", value: law.drawing }],
};

for (const { edit, outcome } of law.cases) {
  const json = patch.applyPatch(structuredClone(original), edits[edit], true).newDocument;
  const candidate = layoutArtifactFromNativeJson(json);
  const drawing = candidate.backgroundDrawing || candidate.pages.some(page => page.backgroundDrawing !== undefined);
  const result = drawing ? "missing-drawing" : validateDocument(candidate) === null ? "accepted" : "graph-refused";
  assert.equal(result, outcome, edit);
}
console.log("Layout's TypeScript graph validator matches all four standalone source cases for a Tender export");

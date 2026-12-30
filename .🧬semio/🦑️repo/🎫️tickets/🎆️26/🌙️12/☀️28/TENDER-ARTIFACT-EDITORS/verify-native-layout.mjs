import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";

const root = new URL("../../../../../../../", import.meta.url);
const tender = new URL("✏️s/🔌️plugins/📑️tender/", root);
const layout = new URL("✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🪪️native-json/🟦️.ts", root);
const { layoutArtifactFromNativeJson, layoutArtifactNativeJson } = await import(layout);
const { layout: publish, readLayoutSnapshot } = await import(new URL("formats/pages.ts", tender));
const { validate } = await import(new URL("model.ts", tender));
assert.ok(process.argv.length > 2, "Supply the native Layout JSON output paths");
for (const name of process.argv.slice(2)) {
  const snapshot = JSON.parse(await readFile(pathToFileURL(resolve(name)), "utf8"));
  const native = layoutArtifactFromNativeJson(snapshot);
  const reopened = layoutArtifactNativeJson(native);
  const source = reopened.dataFields.entries.find(({questionId}) => questionId === "s.tender.tendering").value.value;
  const { unpriced, ...doc } = JSON.parse(source);
  const locale = reopened.dataFields.entries.find(({questionId}) => questionId === "s.tender.layout.locale").value.value;
  const result = readLayoutSnapshot(reopened);
  assert.deepEqual(result.document, doc);
  assert.equal(result.unpriced, unpriced === true);
  const reference = publish(validate(doc), locale === "de", [], unpriced === true);
  const texts = document => Object.fromEntries(document.stories.map(({id,content}) => [id,content]));
  assert.deepEqual(texts(reopened), texts(reference));
  const frames = reopened.pages.flatMap(({frames}) => frames);
  for (const story of reopened.stories) assert.ok(frames.some(frame => frame.storyId === story.id && frame.visible), story.id);
  const firstItem = doc.items.findIndex(item => item.kind === "item");
  if (firstItem >= 0) {
    const changed = structuredClone(reopened);
    const id = "row-" + firstItem + "-quantity";
    changed.stories.find(story => story.id === id).content = "3";
    const updated = readLayoutSnapshot(changed).document;
    assert.equal(updated.items[firstItem].quantity, 3);
    assert.deepEqual(updated, { ...doc, items: doc.items.map((row,index) => index === firstItem ? {...row, quantity:3} : row) });
  }
  console.log(name, reopened.pages.length, "pages passed native Layout and Tender reimport");
}

import assert from "node:assert/strict";
import Ajv from "ajv";
import lodash from "lodash";
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";
const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖋️InkCanvasHost";
const { applyInkDraft, createInkDraftProjection } = await import(pathToFileURL(resolve(root, "🩹️ink-draft/🟦️.ts")).href);
const rows = JSON.parse(await readFile(new URL("🧫️draft-projection-cache.json", import.meta.url), "utf8"));
const schema = JSON.parse(await readFile(new URL("🧬️draft-projection-cache.schema.json", import.meta.url), "utf8"));
const validate = new Ajv().compile(schema);
assert.ok(validate(rows), JSON.stringify(validate.errors));
const block = { id: "a", kind: "text", x: 0, y: 0, width: 10, height: 10, visible: true, locked: false, paragraphs: [] };
const a = { id: "canvas", blocks: [block], assets: {} };
const scenes = { a, b: { ...a, blocks: [{ ...block, x: 40 }] } };
const event = x => ({ event: { operation: "updateBlock", blockId: "a", block: { ...block, x } }, expiresAt: null, submission: null });
const drafts = { x: [event(1)], y: [event(2)], reset: [] };
let calls = 0;
const project = createInkDraftProjection((scene, draft) => { calls++; return applyInkDraft(scene, draft); });
for (const row of rows) {
 const scene = scenes[row.scene], draft = drafts[row.draft];
 const result = project(scene, draft);
 assert.deepEqual(result, applyInkDraft(scene, draft));
 const oracle = lodash.cloneDeep(scene);
 for (const entry of draft) oracle.blocks = oracle.blocks.map(block => block.id === entry.event.blockId ? lodash.cloneDeep(entry.event.block) : block);
 assert.ok(lodash.isEqual(result, oracle), `independent projection: ${row.scene}/${row.draft}`);
 assert.equal(calls, row.calls);
}
console.log(`${rows.length} exact-scene/draft projection cases passed`);

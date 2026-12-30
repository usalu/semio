import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { checkpointOutcomeV1, readCheckpointV1, writeCheckpointV1, discardPublishedCheckpointV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/💾️draft-checkpoint/🟦️.ts";

const fixture = JSON.parse(readFileSync(new URL("./draft-rebase-cases.json", import.meta.url), "utf8"));
const schema = JSON.parse(readFileSync(new URL("./draft-rebase.schema.json", import.meta.url), "utf8"));
const Ajv = createRequire(process.cwd() + "/package.json")("ajv");
const valid = new Ajv().compile(schema);
assert.ok(valid(fixture), JSON.stringify(valid.errors));
const source = readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/✍️input-views/🟦️.tsx", "utf8");
assert.ok(source.includes("checkpoint && checkpoint.draft !== state.published ? checkpoint.base : state.published"));
assert.ok(source.includes("discardPublishedCheckpointV1(checkpointStorage, checkpointKey, published)"));
for (const row of fixture.cases) {
  const values = new Map<string, string>();
  const storage = {
    get length() { return values.size; },
    key(index: number) { return [...values.keys()][index] ?? null; },
    getItem(key: string) { return values.get(key) ?? null; },
    setItem(key: string, value: string) { values.set(key, value); },
    removeItem(key: string) { values.delete(key); },
  } as Storage;
  const key = "test";
  writeCheckpointV1(storage, key, { base: row.base, draft: row.pending });
  const previous = readCheckpointV1(storage, key)!;
  writeCheckpointV1(storage, key, { base: previous && previous.draft !== row.base ? previous.base : row.base, draft: row.draft });
  discardPublishedCheckpointV1(storage, key, row.published);
  const checkpoint = readCheckpointV1(storage, key);
  const result = checkpoint ? checkpointOutcomeV1(checkpoint, row.published) : "discard";
  assert.equal(result, row.current, row.id);
}
console.log("current checkpoint behavior: " + fixture.cases.length + " cases; acknowledged rebase remains a failing desired case");

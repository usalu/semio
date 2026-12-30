import test from "node:test";
import assert from "node:assert/strict";
import { createBrowserDocumentV1, openBrowserDocumentV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🚪️opening/🟦️.ts";
import { chooseStartupDocumentV1, noteLoadedArchiveV1, takesLoadedArchiveV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧭️session/🟦️.ts";
import { createBrowserStoreV1, memoryRecordStoreV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🟦️.ts";
import { browserLibraryV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import fixture from "./document-library-layout-fixture.json" with { type: "json" };

async function setup(key, accepting = true) {
  const store = await createBrowserStoreV1(memoryRecordStoreV1());
  const library = browserLibraryV1(store, {
    async get() { return undefined; },
    async pin() {},
    async hold() {},
    async acknowledge() {},
  }, () => key);
  const steps = [];
  const port = { store, async start(schema) {
    steps.push(`start:${schema}`);
    return {
      async archive() { steps.push("archive"); return Uint8Array.from(fixture.blank.bytes); },
      async load(bytes) { steps.push(`load:${bytes.join(",")}`); },
      async identity() { steps.push("identity"); return fixture.identity; },
      async attach(documentId, storedKey) {
        steps.push(`attach:${documentId}:${storedKey}`);
        assert.ok(await store.read(storedKey), "archive exists before attachment");
        return accepting;
      },
      async publish(name) { steps.push(`publish:${name}`); return true; },
      async discard() { steps.push("discard"); },
    };
  } };
  return { store, library, steps, port, signal: new AbortController().signal };
}

test("Layout blank creates its first stored checkpoint before the editor publication", async () => {
  const { blank, schema } = fixture;
  const { store, library, steps, port, signal } = await setup(blank.key);
  assert.equal(chooseStartupDocumentV1(await library.list(), null, schema), null);
  const key = await createBrowserDocumentV1(port, library, schema, signal);
  assert.equal(key, blank.key);
  assert.deepEqual(steps, blank.steps);
  assert.deepEqual([...((await store.read(key)).bytes)], blank.bytes);
  const saved = chooseStartupDocumentV1(await library.list(), key, schema);
  assert.equal(saved.id, key);
  assert.equal(saved.name, "");
  assert.equal(chooseStartupDocumentV1(await library.list(), key, "other.schema"), null);
});

test("Layout startup restores the selected stored bytes and suppresses only the initial duplicate read-back", async () => {
  const { saved, schema } = fixture;
  const { store, library, steps, port, signal } = await setup(saved.key);
  const key = await library.create(saved.name, schema);
  assert.deepEqual(await store.write(key, Uint8Array.from(saved.bytes), null, { schema }), { ok: true, revision: 1 });
  const selected = chooseStartupDocumentV1(await library.list(), key, schema);
  await openBrowserDocumentV1(port, selected, signal);
  assert.deepEqual(steps, saved.steps);
  noteLoadedArchiveV1("layout:archive-witness", Uint8Array.from(saved.bytes));
  assert.equal(takesLoadedArchiveV1("layout:archive-witness", Uint8Array.from(saved.bytes)), true);
  assert.equal(takesLoadedArchiveV1("layout:archive-witness", Uint8Array.from(saved.bytes)), false);
});

test("a refused new Layout document discards its program and removes the failed catalogue entry and bytes", async () => {
  const { refused, schema } = fixture;
  const { store, library, steps, port, signal } = await setup(refused.key, false);
  await assert.rejects(createBrowserDocumentV1(port, library, schema, signal), /attachment-refused/);
  assert.deepEqual(steps, refused.steps);
  assert.deepEqual(await library.list(), []);
  assert.deepEqual(await library.list({ deleted: true }), []);
  assert.equal(await store.read(refused.key), null);
});


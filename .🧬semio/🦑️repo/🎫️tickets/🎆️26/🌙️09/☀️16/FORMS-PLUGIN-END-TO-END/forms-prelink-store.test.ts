/** 🏪️ Verifies the recovered local browser store against the shared document schema and a neutral fixture. */
import Ajv from "ajv";
import { expect, test } from "bun:test";
import { resolve } from "node:path";
import { createBrowserStoreV1, memoryRecordStoreV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🟦️.ts";
import fixture from "./forms-prelink-store.json";

const root = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store");
const schema = await Bun.file(resolve(root, "🧬️schema/🔣️.json")).json();

test("keeps revisions, rejects conflicting saves and projects the library event history", async () => {
  let time = 0;
  const store = await createBrowserStoreV1(memoryRecordStoreV1(), { now: () => time++ });
  const ajv = new Ajv();
  const validateEvent = ajv.compile({ definitions: schema.definitions, $ref: "#/definitions/Event" });
  const validateEntry = ajv.compile({ definitions: schema.definitions, $ref: "#/definitions/Entry" });
  const validateRead = ajv.compile({ const: fixture.read });
  try {
    await store.create(fixture.id, fixture.name, fixture.schema);
    for (const { bytes, expected, result } of fixture.revisionWrites) {
      expect<unknown>(await store.write(fixture.id, Uint8Array.from(bytes), expected)).toEqual(result);
    }
    const document = await store.read(fixture.id);
    expect(document && validateRead({ ...document, bytes: Array.from(document.bytes) })).toBe(true);
    await store.rename(fixture.id, fixture.rename);
    await store.remove(fixture.id);
    expect(await store.list()).toEqual([]);
    expect((await store.list({ deleted: true })).map(({ name }) => name)).toEqual([fixture.rename]);
    await store.restore(fixture.id);
    const entries = await store.list();
    expect(entries.map(({ name }) => name)).toEqual([fixture.rename]);
    expect(entries.every((entry) => validateEntry(entry))).toBe(true);
    const events = await store.history();
    expect(events.map<string>(({ kind }) => kind)).toEqual(fixture.history);
    expect(events.every((event) => validateEvent(event))).toBe(true);
  } finally {
    store.close();
  }
});

import { afterEach, expect, it } from "vitest";
import { libraryRecoveryV1 } from "../📚️library/🟦️.ts";
import { browserLibraryV1, type BrowserBlobsV1 } from "../../../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import { createBrowserStoreV1, memoryRecordStoreV1 } from "../../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import { withBrowserCustodyV1 } from "../../../../../../🏪️store/🌐️browser-store/🔒️custody/🟦️.ts";
import { takeRecoveryIntentV1 } from "../../../📚️DocumentLibrary/🧭️session/🟦️.ts";
import fixture from "./🔣️replacement.json";

afterEach(() => {
  localStorage.clear();
  sessionStorage.clear();
});

it("publishes a blank replacement under the library custody owner before pointing the next startup at it", async () => {
  const store = await createBrowserStoreV1(memoryRecordStoreV1());
  const locks = { request: async (name: string, _options: LockOptions, run: LockGrantedCallback) => run({ name, mode: "exclusive" } as Lock) } as Pick<LockManager, "request">;
  const blobs: BrowserBlobsV1 = { get: async () => undefined, pin: async () => {}, hold: async (_holder, hashes) => hashes, acknowledge: async () => ({ released: 0, retained: 0 }) };
  await browserLibraryV1(store, blobs, () => fixture.source, locks).create(fixture.name, fixture.schema);
  const create = browserLibraryV1(store, blobs, () => fixture.replacement, locks).create;
  await libraryRecoveryV1(null, async () => store, localStorage, create).leave(fixture.source);
  const entries = await store.list();
  expect(entries.map(entry => entry.id).sort()).toEqual(fixture.expectedIds);
  expect(entries.find(entry => entry.id === fixture.replacement)).toMatchObject({ schema: fixture.schema, name: "" });
  expect(await store.read(fixture.replacement)).toBeNull();
  expect(await withBrowserCustodyV1(locks, fixture.replacement, permit => store.readCustody(fixture.replacement, permit))).toMatchObject({ state: "active", generation: 1 });
  expect(takeRecoveryIntentV1(() => sessionStorage)).toBe(fixture.replacement);
});

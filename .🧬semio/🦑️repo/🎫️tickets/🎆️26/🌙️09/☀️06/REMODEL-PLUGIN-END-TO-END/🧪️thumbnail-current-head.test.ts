import { expect, test } from "bun:test";
import Ajv from "ajv";
import { createHash } from "node:crypto";
import { createBrowserStoreV1, memoryRecordStoreV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🟦️.ts";
import schema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧬️schema/🔣️.json" with { type: "json" };
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧪️tests/🧫️fixtures/thumbnail-authority.json" with { type: "json" };

const bytes = (value: string) => new TextEncoder().encode(value);
test("thumbnail views are authenticated to the current saved generation", async () => {
  const store = await createBrowserStoreV1(memoryRecordStoreV1());
  const [first, second] = fixture.states.map(bytes), picture = bytes(fixture.pictures[0]!);
  expect((await store.write("a", first!, null)).ok).toBe(true);
  expect((await store.entry("a"))?.id).toBe("a");
  const saved = (await store.savedSnapshot("a"))!;
  expect(saved.head.sha256).toBe(createHash("sha256").update(first!).digest("hex"));
  expect(await store.setThumbnailForHead("a", saved.head, picture)).toBe(true);
  const view = (await store.thumbnailHead("a"))!;
  expect(new Ajv({ strict: false }).compile({ definitions: schema.definitions, $ref: "#/definitions/ThumbnailView" })({ ...view, bytes: [...view.bytes] })).toBe(true);
  expect(view.revision).toBe(saved.head.revision);
  expect(view.generation).toBe(saved.head.generation);
  expect(await store.thumbnailForArchive("a", first!)).toEqual(picture);
  expect(await store.thumbnailForArchive("a", second!)).toBeNull();
  expect((await store.write("a", second!, saved.head.revision)).ok).toBe(true);
  expect(await store.thumbnail("a")).toBeNull();
  expect(await store.thumbnailHead("a")).toBeNull();
  expect(await store.thumbnailForArchive("a", first!)).toBeNull();
  expect(await store.setThumbnailForHead("a", saved.head, picture)).toBe(false);
});

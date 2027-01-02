import { File } from "node:buffer";
import sharp from "sharp";
import { afterEach, expect, test, vi } from "vitest";
import { STILL_RECORDS_MAXIMUM_BYTES } from "../🎞️media-import/🖼️still-preparation/🟦️.ts";
import { createPendingPicturesV1, decodePendingPictureV1 } from "./🟦️.ts";
import rows from "./🧪️tests/ownership.json";
import cancellations from "./🧪️tests/cancellation.json";
afterEach(()=>vi.unstubAllGlobals());
test.each(rows)("$name", async row => {
  let current = row.name !== "before-header";
  const png = await sharp({ create: { width: 400, height: 200, channels: 3, background: "#606060" } }).png().toBuffer();
  const { width, height } = await sharp(png).metadata();
  const file = new File([png], "test.png", { type: "image/png" });
  const slice = file.slice.bind(file);
  const header = Promise.withResolvers<void>(), orientation = Promise.withResolvers<void>();
  const readingOrientation = Promise.withResolvers<void>(), decoding = Promise.withResolvers<void>();
  const bitmap = Promise.withResolvers<ImageBitmap>(), close = vi.fn();
  const readHeader = vi.fn(async (read: () => Promise<ArrayBuffer>) => { await header.promise; return read(); });
  const readOrientation = vi.fn(async (read: () => Promise<ArrayBuffer>) => { readingOrientation.resolve(); await orientation.promise; return read(); });
  vi.spyOn(file, "slice").mockImplementation((...range) => {
    const blob = slice(...range);
    const read = blob.arrayBuffer.bind(blob);
    const gate = range[1] === STILL_RECORDS_MAXIMUM_BYTES ? readOrientation : readHeader;
    return Object.assign(blob, { arrayBuffer: () => gate(read) });
  });
  const create = vi.fn(() => { decoding.resolve(); return bitmap.promise; });
  vi.stubGlobal("createImageBitmap", create);
  const result = decodePendingPictureV1(file, () => current);
  if (row.name === "during-header") current = false;
  header.resolve();
  if (row.name === "during-orientation") {
    expect(await Promise.race([readingOrientation.promise.then(() => true), result.then(() => false)])).toBe(true);
    current = false;
  }
  orientation.resolve();
  if (row.bitmap > 0) expect(await Promise.race([decoding.promise.then(() => true), result.then(() => false)])).toBe(true);
  if (row.name === "during-bitmap") current = false;
  bitmap.resolve({ width: 200, height: 100, close } as ImageBitmap);
  const decoded = await result;
  expect(readHeader).toHaveBeenCalledTimes(row.header);
  expect(readOrientation).toHaveBeenCalledTimes(row.orientation);
  expect(create).toHaveBeenCalledTimes(row.bitmap);
  expect(close).toHaveBeenCalledTimes(row.close);
  expect(Boolean(decoded)).toBe(row.result);
  if (decoded) expect([decoded.width, decoded.height]).toEqual([width, height]);
});

for (const row of cancellations) test(`cancels only the exact ${row.name}`, () => {
  const store = createPendingPicturesV1(), abort = vi.fn(), otherAbort = vi.fn();
  const base = { owner: "owner", name: "photo.png", width: 0, height: 0, image: null };
  let current = true;
  const entry = store.begin({ ...base, current: () => current, cancel: abort });
  store.begin({ ...base, current: () => true, cancel: otherAbort });
  const click = store.visible(base.owner)[0]!.cancel;
  current = row.current;
  if (row.dropped) entry.drop();
  for (let attempt = 0; attempt < row.clicks; attempt++) click();
  expect(abort).toHaveBeenCalledTimes(row.abort);
  expect(otherAbort).not.toHaveBeenCalled();
  expect(store.visible(base.owner)).toHaveLength(1);
});

test("a hidden document cannot cancel its transfer through an old button", () => {
  const store = createPendingPicturesV1(), abort = vi.fn();
  const hideFirst = store.see("owner", "first");
  const entry = store.begin({ owner: "owner", name: "photo.png", current: () => true, width: 0, height: 0, image: null, cancel: abort });
  const click = store.visible("owner")[0]!.cancel;
  const hideSecond = store.see("owner", "second");
  hideFirst();
  click();
  expect(abort).not.toHaveBeenCalled();
  expect(store.visible("owner")).toEqual([]);
  entry.drop();
  hideSecond();
});

import { File } from "node:buffer";
import sharp from "sharp";
import { expect, test, vi } from "vitest";
import fixture from "./🧪️tests/still-orientation.json";
import { readPendingStillOrientationV1 } from "./🧭️still-orientation.ts";

test.each(fixture.orientations)("reads JPEG orientation %i from the bounded header like sharp", async orientation => {
  const encoded = await sharp({ create: { width: 16, height: 12, channels: 3, background: "#2468ac" } }).withMetadata({ orientation }).jpeg().toBuffer();
  const file = new File([encoded], "image.jpg", { type: "image/jpeg" });
  const slice = vi.spyOn(file, "slice");
  const expected = (await sharp(encoded).metadata()).orientation;
  expect(await readPendingStillOrientationV1(file, new Uint8Array(encoded), () => true)).toBe(expected);
  expect(slice).not.toHaveBeenCalled();
});

test("stops on cancellation and ignores non-JPEG or incomplete metadata", async () => {
  const encoded = await sharp({ create: { width: 16, height: 12, channels: 3, background: "#2468ac" } }).withMetadata({ orientation: 6 }).jpeg().toBuffer();
  const file = new File([encoded], "image.jpg");
  const slice = vi.spyOn(file, "slice");
  expect(await readPendingStillOrientationV1(file, new Uint8Array(encoded), () => false)).toBeUndefined();
  expect(await readPendingStillOrientationV1(file, new Uint8Array(encoded.subarray(0, 10)), () => true)).toBeUndefined();
  expect(await readPendingStillOrientationV1(file, new Uint8Array([0x89, 0x50, 0x4e, 0x47]), () => true)).toBeUndefined();
  expect(slice).not.toHaveBeenCalled();
});

import { test, expect } from "bun:test";
import sharp from "sharp";
import Ajv from "ajv/dist/2020";
import fixture from "./psd-mounted-acceptance.json";
import schema from "./psd-mounted-acceptance.schema.json";
import { editablePsdLayersV1, editablePsdPixelsV1 } from "./site/raster-editable-psd-gate.ts";

test("layered PSD acceptance pixels agree with Sharp", async () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const top = [...fixture.layer.rgba];
  fixture.layer.mask.forEach((value, i) => { top[i * 4 + 3] = Math.round(value * fixture.layer.opacity / 255); });
  const raw = { width: fixture.width, height: fixture.height, channels: 4 as const };
  const image = await sharp(Buffer.from(fixture.base.rgba), { raw }).composite([{ input: Buffer.from(top), raw }]).raw().toBuffer();
  expect([...image]).toEqual(fixture.initialRgba);
  const edited = await sharp(Buffer.from(fixture.base.rgba), { raw }).raw().toBuffer();
  expect([...edited]).toEqual(fixture.editedRgba);
  expect(fixture.layer.mask).toEqual([255, 0]);
});

test("the browser witness requires editable layers and a separately bound mask", () => {
  const base = { name: fixture.base.name, kind: "pixel", id: "base", imageKey: "image-base", visible: true };
  const top = { name: fixture.layer.name, kind: "pixel", id: "top", imageKey: "image-top", visible: true, opacity: fixture.layer.opacity / 255, mask: { enabled: true, imageKey: "image-mask" } };
  const group = { name: fixture.group, kind: "group", id: "group", visible: true, children: [top] };
  expect(editablePsdLayersV1([base, group])).toEqual({ base, group, top });
  expect(editablePsdLayersV1([base, top, { ...group, children: [] }])).toBeNull();
  expect(editablePsdLayersV1([group, base])).toBeNull();
  expect(editablePsdLayersV1([base, { ...group, children: [{ ...top, mask: { ...top.mask, enabled: false } }] }])).toBeNull();
  expect(editablePsdLayersV1([base, { ...group, children: [{ ...top, opacity: 1 }] }])).toBeNull();
  expect(editablePsdLayersV1([base, { ...group, children: [{ ...top, mask: { ...top.mask, imageKey: top.imageKey } }] }])).toBeNull();
  expect(editablePsdLayersV1([base, { ...group, children: [top, top] }])).toBeNull();
});

test("the browser witness checks every pixel and preserves the imported position across edits", async () => {
  const raw = { width: 7, height: 5, channels: 4 as const };
  const png = async (rgba: number[], left: number) => await sharp(Buffer.alloc(7 * 5 * 4), { raw })
    .composite([{ input: Buffer.from(rgba), raw: { width: 2, height: 1, channels: 4 }, left, top: 3 }]).raw().toBuffer();
  const first = await png(fixture.initialRgba, 4);
  const position = editablePsdPixelsV1({ data: first, info: raw }, fixture.initialRgba);
  expect(position).toEqual({ x: 4, y: 3 });
  expect(editablePsdPixelsV1({ data: await png(fixture.editedRgba, 4), info: raw }, fixture.editedRgba, position)).toEqual(position);
  expect(() => editablePsdPixelsV1({ data: first, info: raw }, fixture.editedRgba)).toThrow();
  const moved = await png(fixture.editedRgba, 2);
  expect(() => editablePsdPixelsV1({ data: moved, info: raw }, fixture.editedRgba, position)).toThrow();
  first[3] = 255;
  expect(() => editablePsdPixelsV1({ data: first, info: raw }, fixture.initialRgba)).toThrow();
});

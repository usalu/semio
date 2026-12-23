/** 🧮️ The shared reading of the pixel case fixtures: each leaf's `🔣️.json` names a `width × height` image, the mutation on
 * it, the pixels it leaves and the rectangle its undo writes back. `sharp` is the compositor that judges them. */
import { expect } from "bun:test";
import sharp from "sharp";
import { semioSchemaAjvV1 } from "@semio-tech/framework/schema/oracles/validator";

export interface PixelRectangle { x: number; y: number; width: number; height: number }
export interface PixelCase { name: string; target?: string; mutation: Record<string, any>; source?: number[]; expected?: number[]; undo?: PixelRectangle; refused?: string }
export interface PixelFixture { width: number; height: number; cases: PixelCase[] }

export function pixelCases(fixture: unknown) {
  const { width, height, cases } = fixture as PixelFixture;
  const raw = { raw: { width, height, channels: 4 as const } };
  const applied = cases.filter((entry) => entry.refused === undefined);
  const row = (name: string) => {
    const found = applied.find((entry) => entry.name === name)!;
    return { ...found, source: Uint8Array.from(found.source!), expected: Uint8Array.from(found.expected!), undo: found.undo! };
  };
  const pixels = async (image: sharp.Sharp) => new Uint8Array(await image.ensureAlpha().raw().toBuffer());
  const worst = (a: Uint8Array, b: Uint8Array) => a.reduce((most, value, index) => Math.max(most, Math.abs(value - b[index]!)), 0);
  const selected = (name: string): Uint8Array => {
    const mask = new Uint8Array(width * height).fill(255);
    const spans = row(name).mutation.selection as { start: number; length: number; coverage: number }[] | null;
    if (!spans) return mask;
    mask.fill(0);
    for (const span of spans) mask.fill(span.coverage, span.start, span.start + span.length);
    return mask;
  };
  const onlySelected = (name: string, theirs: Uint8Array): Uint8Array => {
    const { source } = row(name), mask = selected(name);
    return source.map((value, index) => (mask[index >> 2] ? theirs[index]! : value));
  };
  const schemaAccepts = (schema: object) => {
    const validate = semioSchemaAjvV1({ allErrors: true }).compile(schema);
    for (const { name, mutation } of cases) expect(validate(mutation), name).toBe(true);
    return validate;
  };
  const undoRestoresThrough = async () => {
    for (const { name } of applied) {
      const { source, expected, undo } = row(name);
      const before = await sharp(source, raw).extract({ left: undo.x, top: undo.y, width: undo.width, height: undo.height }).raw().toBuffer();
      const restored = await pixels(sharp(expected, raw).composite([{ input: before, raw: { width: undo.width, height: undo.height, channels: 4 }, left: undo.x, top: undo.y }]));
      expect(restored, name).toEqual(source);
    }
  };
  return { width, height, raw, applied, row, pixels, worst, selected, onlySelected, schemaAccepts, undoRestoresThrough };
}

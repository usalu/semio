/** 🌈️ The gradient case of `replace-fill` in the TypeScript model: a solid fill replaces the gradient and its inverse restores the original bytes.
 * @see ../../🧬️schema/🔣️.json */
import { expect, test } from "bun:test";
import { parseSemioDrawingSnapshot, type SemioDrawingSnapshot } from "../../../../📸️snapshot/🟦️.ts";
import { semioDrawingSnapshotFromNativeJson, semioDrawingSnapshotNativeJson } from "../../../../../🚪️io/📝️text/📸️snapshot/🪪️native-json/🟦️.ts";
import type { ReplaceFill } from "../../../🟦️.ts";
import before from "../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🪣replace-fill/🌈️flattens/📸️snapshot/⬅️before/🔣️.json";
import after from "../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🪣replace-fill/🌈️flattens/📸️snapshot/➡️after/🔣️.json";
import mutation from "../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🪣replace-fill/🌈️flattens/🦠️mutation/🔣️.json";

const read = (value: unknown): SemioDrawingSnapshot => parseSemioDrawingSnapshot(semioDrawingSnapshotFromNativeJson(value));
const bytes = (value: SemioDrawingSnapshot): string => JSON.stringify(semioDrawingSnapshotNativeJson(value));

const replaceFill = (snapshot: SemioDrawingSnapshot, payload: ReplaceFill): [SemioDrawingSnapshot, ReplaceFill] => {
  const old = snapshot.styles.find((style) => style.name === payload.style_name)!;
  const inverse: ReplaceFill = { style_name: old.name, new_fill: old.fill === undefined ? null : old.fill, new_gradient: old.paint?.gradient ?? null };
  const { gradient: _, ...rest } = old.paint ?? {};
  const paint = payload.new_gradient === null ? rest : { gradient: payload.new_gradient, ...rest };
  const style = { ...old, fill: payload.new_fill ?? undefined, paint: Object.keys(paint).length === 0 ? undefined : paint };
  return [{ ...snapshot, styles: snapshot.styles.map((held) => (held === old ? style : held)) }, inverse];
};

test("a solid fill replaces a gradient and the inverse restores the original bytes", () => {
  const base = read(before);
  const fill = read(after).styles[0]!.fill!;
  expect(mutation.ReplaceFill.new_gradient).toBeNull();
  const [replaced, inverse] = replaceFill(base, { style_name: mutation.ReplaceFill.style_name, new_fill: fill, new_gradient: null });
  expect(bytes(replaced)).toBe(bytes(read(after)));
  expect(bytes(replaceFill(replaced, inverse)[0])).toBe(bytes(base));
});

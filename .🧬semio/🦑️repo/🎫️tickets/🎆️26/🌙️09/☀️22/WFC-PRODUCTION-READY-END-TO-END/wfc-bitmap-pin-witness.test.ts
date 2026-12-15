import { expect, test } from "bun:test";
import { bitmapPinProjection } from "./wfc-bitmap-pin-witness";

test("requires every coordinate exactly once and preserves pin colors", () => {
  const layers = Array.from({ length: 4096 }, (_, i) => ({ id: `out-pin-${i % 64}-${Math.floor(i / 64)}`, color: i % 3 }));
  const result = bitmapPinProjection(JSON.stringify(layers));
  expect(result).not.toBeNull();
  expect(bitmapPinProjection(JSON.stringify(layers.slice(1)))).toBeNull();
  expect(bitmapPinProjection(JSON.stringify([...layers, layers[0]]))).toBeNull();
  const changed = layers.map((v, i) => i ? v : { ...v, color: 9 });
  expect(bitmapPinProjection(JSON.stringify(changed))).not.toEqual(result);
  expect(bitmapPinProjection(JSON.stringify([...layers].reverse()))).toEqual(result);
  expect(bitmapPinProjection("invalid")).toBeNull();
});

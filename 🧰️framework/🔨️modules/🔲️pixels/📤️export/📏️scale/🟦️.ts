/** 📏️ TypeScript twin of the export size and banded resize (`🦀️.rs`). */
import { MAXIMUM_PIXELS, MAXIMUM_RESIZE_REDUCTION, MAXIMUM_SIDE, ResizeJob, type ResampleFilterV1 } from "../../🔁️resample/🟦️.ts";
import { MAXIMUM_PERCENT, type ScaleErrorCode, type ScaleRequestV1 } from "./🧬️schema/🟦️.ts";

export * from "./🧬️schema/🟦️.ts";

export class ScaleError extends Error {
  constructor(readonly code: ScaleErrorCode) { super(code); }
}
const fail = (code: ScaleErrorCode): never => { throw new ScaleError(code); };

const otherSide = (side: number, from: number, to: number) => Math.max(1, Math.floor((side * to + Math.floor(from / 2)) / Math.max(1, from)));

export function resolveScale({ percent, width: wide, height: tall }: ScaleRequestV1, width: number, height: number): [number, number] | null {
  const within = (side: number | undefined) => side === undefined || (side >= 1 && side <= MAXIMUM_SIDE);
  let size: [number, number];
  if (percent !== undefined) {
    if (wide !== undefined || tall !== undefined || percent < 1 || percent > MAXIMUM_PERCENT) fail("raster.export.scale-invalid");
    const side = (value: number) => Math.max(1, Math.floor((value * percent + 50) / 100));
    size = [side(width), side(height)];
  } else {
    if (wide === undefined && tall === undefined) return null;
    if (!within(wide) || !within(tall)) fail("raster.export.scale-invalid");
    size = wide !== undefined && (tall === undefined || wide * height <= tall * width) ? [wide, otherSide(wide, width, height)] : [otherSide(tall!, height, width), tall!];
  }
  if (size[0] > MAXIMUM_SIDE || size[1] > MAXIMUM_SIDE || size[0] * size[1] > MAXIMUM_PIXELS) fail("raster.export.scale-too-large");
  if (width > size[0] * MAXIMUM_RESIZE_REDUCTION || height > size[1] * MAXIMUM_RESIZE_REDUCTION) fail("raster.export.scale-too-small");
  return size[0] === width && size[1] === height ? null : size;
}

/** 🧱️ Resizes `source` rows offered in bands of `sourceBand` rows, yielding destination windows in order. */
export function* scaledBands(source: Uint8Array, from: readonly [number, number], to: readonly [number, number], filter: ResampleFilterV1, sourceBand = 256, units = 4096): Generator<{ firstRow: number; rows: Uint8Array }> {
  const stride = from[0] * 4;
  const bandRows = Math.min(256, Math.max(8, Math.floor(256 * to[1] / from[1])));
  let held = new Uint8Array(0), heldFirst = 0, offered = 0;
  for (let next = 0; next < to[1];) {
    const height = Math.min(bandRows, to[1] - next);
    const job = new ResizeJob(from, to, filter, { x: 0, y: next, width: to[0], height });
    const rect = job.sourceRect, end = rect.y + rect.height;
    if (rect.y > heldFirst) {
      held = held.slice(Math.min(held.length, (rect.y - heldFirst) * stride));
      heldFirst = rect.y;
    }
    for (let have = heldFirst + held.length / stride; have < end; have = heldFirst + held.length / stride) {
      const bandEnd = Math.min(from[1], offered + sourceBand);
      if (have >= bandEnd) { offered += sourceBand; continue; }
      const taken = source.subarray(have * stride, Math.min(end, bandEnd) * stride);
      const grown = new Uint8Array(held.length + taken.length);
      grown.set(held);
      grown.set(taken, held.length);
      held = grown;
    }
    let input = held.subarray(0, rect.height * stride);
    if (rect.width !== from[0]) input = Uint8Array.from({ length: rect.width * rect.height * 4 }, (_, i) => input[Math.floor(i / (rect.width * 4)) * stride + rect.x * 4 + i % (rect.width * 4)]!);
    const rows = new Uint8Array(to[0] * height * 4);
    while (!job.step(input, rows, units).done);
    yield { firstRow: next, rows };
    next += height;
  }
}

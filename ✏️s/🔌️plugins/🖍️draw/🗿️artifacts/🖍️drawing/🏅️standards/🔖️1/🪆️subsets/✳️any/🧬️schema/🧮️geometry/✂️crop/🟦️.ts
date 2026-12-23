/** ✂️ Non-destructive image cropping: the crop is in asset pixels, the frame in the layer's local units. */

export type ImageRect = [number, number, number, number];
type Pair = readonly [number, number];
export type ImageFrame = { crop: ImageRect | null; offset: [number, number]; size: [number, number] };

const ANCHORS: readonly Pair[] = [[0, 0], [0.5, 0], [1, 0], [1, 0.5], [1, 1], [0.5, 1], [0, 1], [0, 0.5]];
const usable = (values: readonly number[]) => values.every(value => Number.isFinite(value) && value > 0);
const shown = (crop: Readonly<ImageRect> | null, [width, height]: Pair): Readonly<ImageRect> => crop ?? [0, 0, width, height];
const clamp = (value: number, low: number, high: number) => Math.min(Math.max(value, low), high);
const framed = (asset: Pair, crop: ImageRect, offset: [number, number], size: [number, number]): ImageFrame => ({
  crop: crop[0] === 0 && crop[1] === 0 && crop[2] === asset[0] && crop[3] === asset[1] ? null : [crop[0] + 0, crop[1] + 0, crop[2], crop[3]],
  offset: [offset[0] + 0, offset[1] + 0],
  size,
});

/** 🪣️ Fill: the largest centred crop with the frame's aspect. */
export function imageFill(asset: Pair, frame: Pair): ImageFrame | null {
  if (!usable(asset) || !usable(frame)) return null;
  const scale = Math.max(frame[0] / asset[0], frame[1] / asset[1]);
  const size: Pair = [Math.min(frame[0] / scale, asset[0]), Math.min(frame[1] / scale, asset[1])];
  return framed(asset, [(asset[0] - size[0]) / 2, (asset[1] - size[1]) / 2, size[0], size[1]], [0, 0], [frame[0], frame[1]]);
}

/** 📦️ Fit: the whole picture inside the frame, the frame shrinking around its centre. */
export function imageFit(asset: Pair, frame: Pair): ImageFrame | null {
  if (!usable(asset) || !usable(frame)) return null;
  const scale = Math.min(frame[0] / asset[0], frame[1] / asset[1]);
  const size: [number, number] = [asset[0] * scale, asset[1] * scale];
  return { crop: null, offset: [(frame[0] - size[0]) / 2, (frame[1] - size[1]) / 2], size };
}

/** ↩️ Reset: the whole picture at one local unit per pixel, the top left corner kept. */
export function imageReset(asset: Pair): ImageFrame | null {
  return usable(asset) ? { crop: null, offset: [0, 0], size: [asset[0], asset[1]] } : null;
}

/** 🎛️ Drags one of the eight crop handles by `delta` local units: pixels stay where they are, the edges stop at the picture and at one source pixel. */
export function imageCropResize(asset: Pair, crop: Readonly<ImageRect> | null, frame: Pair, handle: number, delta: Pair): ImageFrame | null {
  const [x, y, width, height] = shown(crop, asset);
  const at = ANCHORS[handle];
  if (!at || !usable(asset) || !usable(frame) || !usable([width, height]) || !delta.every(Number.isFinite)) return null;
  const axis = (index: 0 | 1, start: number, length: number) => {
    const scale = frame[index] / length;
    let low = 0, high = frame[index];
    if (at[index] === 0) low = clamp(delta[index], -start * scale, frame[index] - scale);
    if (at[index] === 1) high = clamp(frame[index] + delta[index], scale, (asset[index] - start) * scale);
    return [start + low / scale, (high - low) / scale, low, high - low] as const;
  };
  const left = axis(0, x, width), top = axis(1, y, height);
  return framed(asset, [left[0], top[0], left[1], top[1]], [left[2], top[2]], [left[3], top[3]]);
}

/** ✋️ Pans the picture inside an unchanged frame. */
export function imageCropPan(asset: Pair, crop: Readonly<ImageRect> | null, frame: Pair, delta: Pair): ImageFrame | null {
  const [x, y, width, height] = shown(crop, asset);
  if (!usable(asset) || !usable(frame) || !usable([width, height]) || !delta.every(Number.isFinite)) return null;
  const left = clamp(x - (delta[0] * width) / frame[0], 0, Math.max(asset[0] - width, 0));
  const top = clamp(y - (delta[1] * height) / frame[1], 0, Math.max(asset[1] - height, 0));
  return framed(asset, [left, top, width, height], [0, 0], [frame[0], frame[1]]);
}

/** 👻️ Where the whole picture lies in local units, shown dimmed behind the frame while cropping. */
export function imageSourceRectangle(asset: Pair, crop: Readonly<ImageRect> | null, frame: Pair): ImageRect | null {
  const [x, y, width, height] = shown(crop, asset);
  if (!usable(asset) || !usable(frame) || !usable([width, height])) return null;
  const scale = [frame[0] / width, frame[1] / height] as const;
  return [0 - x * scale[0], 0 - y * scale[1], asset[0] * scale[0], asset[1] * scale[1]];
}

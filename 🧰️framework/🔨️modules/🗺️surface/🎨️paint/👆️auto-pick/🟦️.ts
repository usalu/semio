/** 👆️ Which layer the move tool picks under a point, the TypeScript twin of `🦀️.rs`: the topmost visible, unlocked layer
 * whose composited alpha there is not zero, over the layer forest of the raster document. */
import { maskCoverage } from "../../../🔲️pixels/🧩️compositing/🗂️layers/🟦️.ts";
import { multiply, pixelAt, type CompositeAffine } from "../../../🔲️pixels/🧩️compositing/🟦️.ts";

export type PickTransform = Readonly<{ x: number; y: number; a: number; b: number; c: number; d: number }>;
export type PickMask = Readonly<{ enabled?: boolean; invert?: boolean; linked?: boolean; imageKey?: string | null; transform?: PickTransform; width?: number | null; height?: number | null }>;
export type PickLayer = Readonly<{ kind: string; id: string; visible?: boolean; locked?: boolean; clipping?: boolean; opacity?: number; transform?: PickTransform; mask?: PickMask | null; width?: number | null; height?: number | null; imageKey?: string | null; children?: readonly PickLayer[] }>;
export type PickImage = Readonly<{ width: number; height: number; pixels: Uint8Array | Uint8ClampedArray }>;
export type PickHit = Readonly<{ id: string; groups: readonly string[] }>;
export type PickImages = (key: string) => PickImage | null | undefined;
export type PendingSelection = Readonly<{ previous: readonly string[]; ids: readonly string[] }>;

/** 🎚️ The smallest composited alpha that shows in an 8-bit picture. */
const VISIBLE_ALPHA = 0.5 / 255;
const DEPTH_LIMIT = 32;
const IDENTITY: CompositeAffine = [1, 0, 0, 1, 0, 0];

type Query = Readonly<{ x: number; y: number; image: PickImages }>;
type Painted = Readonly<{ alpha: number; hit: PickHit | null }>;
const NOTHING: Painted = { alpha: 0, hit: null };

const matrix = (value: PickTransform | undefined): CompositeAffine => (value ? [value.a, value.b, value.c, value.d, value.x, value.y] : IDENTITY);
const centered = (width: number, height: number, image: PickImage): CompositeAffine => [width / Math.max(1, image.width), 0, 0, height / Math.max(1, image.height), -width / 2, -height / 2];

/** 🔢️ The offset of the image pixel a placement puts under the point, `-1` off the grid or for a degenerate placement. */
function sample([a, b, c, d, e, f]: CompositeAffine, { x, y }: Query, image: PickImage): number {
  const determinant = a * d - b * c;
  if (!Number.isFinite(determinant) || Math.abs(determinant) < 1e-12) return -1;
  const [column, row] = pixelAt((d * (x - e) - c * (y - f)) / determinant, (a * (y - f) - b * (x - e)) / determinant);
  return column >= 0 && row >= 0 && column < image.width && row < image.height ? (row * image.width + column) * 4 : -1;
}

function coverage(mask: PickMask | null | undefined, parent: CompositeAffine, owner: CompositeAffine, query: Query): number {
  if (!mask || mask.enabled === false) return 1;
  if (mask.imageKey == null) return mask.invert ? 0 : 1;
  const image = query.image(mask.imageKey);
  if (!image) return 1;
  const world = multiply(multiply(parent, mask.linked === false ? IDENTITY : owner), matrix(mask.transform));
  const at = sample(multiply(world, centered(mask.width ?? image.width, mask.height ?? image.height, image)), query, image);
  const value = at < 0 ? 0 : maskCoverage(image.pixels[at]!, image.pixels[at + 1]!, image.pixels[at + 2]!, image.pixels[at + 3]!) / 255;
  return mask.invert ? 1 - value : value;
}

function layerAt(layer: PickLayer, parent: CompositeAffine, inherited: number, groups: string[], query: Query): Painted {
  const opacity = Math.min(1, Math.max(0, layer.opacity ?? 1));
  if (layer.visible === false || opacity <= 0) return NOTHING;
  const owner = matrix(layer.transform);
  if (layer.kind === "pixel") {
    const image = query.image(layer.imageKey ?? `layer:${layer.id}`);
    if (!image) return NOTHING;
    const at = sample(multiply(multiply(parent, owner), centered(layer.width ?? image.width, layer.height ?? image.height, image)), query, image);
    if (at < 0) return NOTHING;
    const alpha = (image.pixels[at + 3]! / 255) * opacity * coverage(layer.mask, parent, owner, query);
    return { alpha, hit: alpha * inherited >= VISIBLE_ALPHA && !layer.locked ? { id: layer.id, groups: [...groups] } : null };
  }
  if (layer.kind !== "group") return NOTHING;
  const factor = opacity * coverage(layer.mask, parent, owner, query);
  if (factor <= 0 || groups.length >= DEPTH_LIMIT) return NOTHING;
  groups.push(layer.id);
  const inner = siblingsAt(layer.children ?? [], multiply(parent, owner), inherited * factor, groups, query);
  groups.pop();
  return { alpha: inner.alpha * factor, hit: layer.locked ? null : inner.hit };
}

/** 📚️ One sibling list from the bottom up, a clipping run drawn atop its base as the compositor does. */
function siblingsAt(layers: readonly PickLayer[], parent: CompositeAffine, inherited: number, groups: string[], query: Query): Painted {
  let alpha = 0, hit: PickHit | null = null;
  for (let at = 0; at < layers.length; ) {
    const base = layers[at]!;
    let end = at + 1;
    if (!base.clipping && (base.visible === false || base.kind === "pixel" || base.kind === "group")) while (layers[end]?.clipping) end++;
    const own = layerAt(base, parent, inherited, groups, query);
    hit = own.hit ?? hit;
    if (own.alpha > 0) for (const clipped of layers.slice(at + 1, end)) hit = layerAt(clipped, parent, inherited * own.alpha, groups, query).hit ?? hit;
    alpha += own.alpha * (1 - alpha);
    at = end;
  }
  return { alpha, hit };
}

/** 🎯️ The topmost visible, unlocked pixel layer with non-zero alpha at `point` (document pixels). The whole document pixel
 * under it answers as the picture shows it: by its centre, where the compositor samples. */
export function pickLayer(layers: readonly PickLayer[], point: readonly [number, number], image: PickImages): PickHit | null {
  const [column, row] = pixelAt(point[0], point[1]);
  return siblingsAt(layers, IDENTITY, 1, [], { x: column + 0.5, y: row + 0.5, image }).hit;
}

/** 🔀️ Auto-select is the view option, inverted while Control or Command is held. */
export const autoSelectArmed = (option: boolean, ctrlOrMeta: boolean): boolean => option !== ctrlOrMeta;

/** 🖱️ The selection after a press picked `hit`, `null` when it stays. `extend` (Shift) toggles the picked layer and never
 * empties the selection. */
export function pickedSelection(current: readonly string[], hit: PickHit | null, extend: boolean): string[] | null {
  if (!hit) return null;
  if (extend) {
    if (!current.includes(hit.id)) return [...current, hit.id];
    return current.length > 1 ? current.filter((id) => id !== hit.id) : null;
  }
  return current.some((id) => id === hit.id || hit.groups.includes(id)) ? null : [hit.id];
}

/** 🔁️ The pending ids while the framework still reports the selection from before the pick, otherwise the report. */
export function resolveSelection(pending: PendingSelection | null, incoming: readonly string[]): { ids: readonly string[]; pending: PendingSelection | null } {
  const waiting = !!pending && pending.previous.length === incoming.length && pending.previous.every((id, index) => id === incoming[index]);
  return waiting ? { ids: pending.ids, pending } : { ids: incoming, pending: null };
}

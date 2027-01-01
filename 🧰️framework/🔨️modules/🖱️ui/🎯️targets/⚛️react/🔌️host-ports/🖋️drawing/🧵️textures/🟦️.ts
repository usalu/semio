/** 🧵️ The mean colour of every textured primitive of a scene, read once per geometry and texture. */
import * as THREE from "three";
import { isIconMesh } from "../../🧊️scene-objects/🟦️.ts";
import { TextureMean, type TexturePixels, type TextureWrap } from "../../🎨️texture-mean/🟦️.ts";
import type { Primitive } from "../🧊️model/🟦️.ts";
import type { Slices } from "../⏱️slices/🟦️.ts";
import { prepareAlphaRange, type AlphaRangeIndex } from "./alpha-range";

/** 🗺️ By primitive slot and material index the linear mean of the base colour texture; untextured places stay empty. */
export type TextureMeans = readonly ((readonly (readonly [number, number, number] | undefined)[]) | undefined)[];

type Mean = readonly [number, number, number] | undefined;
type MeanEntry = { state: readonly unknown[]; value: Mean };
const KNOWN = new WeakMap<THREE.BufferGeometry, Map<number, MeanEntry>>();

const wrap = (mode: THREE.Wrapping): TextureWrap => (mode === THREE.RepeatWrapping ? "repeat" : mode === THREE.MirroredRepeatWrapping ? "mirror" : "clamp");

/** 🖼️ The texels of a texture: its data, or its decoded image read back through a canvas. */
function texels({ image }: THREE.Texture): TexturePixels | undefined {
  const { width, height, data } = (image ?? {}) as { width?: number; height?: number; data?: unknown };
  if (!width || !height) return undefined;
  if (data) return (data instanceof Uint8Array || data instanceof Uint8ClampedArray) && data.length === width * height * 4 ? { width, height, data } : undefined;
  const canvas = typeof OffscreenCanvas !== "undefined" ? new OffscreenCanvas(width, height) : typeof document !== "undefined" ? document.createElement("canvas") : undefined;
  if (!canvas) return undefined;
  canvas.width = width; canvas.height = height;
  const context = canvas.getContext("2d", { willReadFrequently: true }) as OffscreenCanvasRenderingContext2D | CanvasRenderingContext2D | null;
  context?.drawImage(image as CanvasImageSource, 0, 0);
  return context?.getImageData(0, 0, width, height);
}

/** 🧭 A texture alpha sampler in geometry UV coordinates and transformed, unwrapped texture coordinates. */
export interface TextureAlpha {
  readonly channel: number;
  readonly width: number;
  readonly height: number;
  readonly wrapS: TextureWrap;
  readonly wrapT: TextureWrap;
  readonly linear: boolean;
  readonly constant: number | undefined;
  readonly samplingState: readonly unknown[];
  uv(u: number, v: number): [number, number];
  sample(u: number, v: number): number;
  sampleMapped(u: number, v: number): number;
}

type AlphaChannel = { width: number; height: number; constant: number | undefined; data: Uint8Array | undefined };
type AlphaCache = { image: unknown; imageData: unknown; width: number | undefined; height: number | undefined; version: number; sourceVersion: number; channels: Partial<Record<"map" | "alphaMap", AlphaChannel>> };
const ALPHA = new WeakMap<THREE.Texture, AlphaCache>();
const ALPHA_SAMPLERS = new WeakMap<TextureAlpha, AlphaChannel>();
const ALPHA_RANGES = new WeakMap<AlphaChannel, AlphaRangeIndex>();

function alphaChannel(texture: THREE.Texture, kind: "map" | "alphaMap"): AlphaChannel | undefined {
  const image = texture.image as { data?: unknown; width?: number; height?: number } | undefined;
  let cache = ALPHA.get(texture);
  if (!cache || cache.image !== image || cache.imageData !== image?.data || cache.width !== image?.width || cache.height !== image?.height || cache.version !== texture.version || cache.sourceVersion !== texture.source.version) {
    cache = { image, imageData: image?.data, width: image?.width, height: image?.height, version: texture.version, sourceVersion: texture.source.version, channels: {} };
    ALPHA.set(texture, cache);
  }
  if (cache.channels[kind]) return cache.channels[kind];
  let pixels: TexturePixels | undefined;
  try { pixels = texels(texture); } catch { return undefined; }
  if (!pixels) return undefined;
  const component = kind === "map" ? 3 : 1;
  const data = new Uint8Array(pixels.width * pixels.height);
  let constant: number | undefined = pixels.data[component]!;
  for (let i = 0; i < data.length; i++) {
    data[i] = pixels.data[i * 4 + component]!;
    if (data[i] !== constant) constant = undefined;
  }
  return (cache.channels[kind] = { width: pixels.width, height: pixels.height, constant: constant === undefined ? undefined : constant / 255, data: constant === undefined ? data : undefined });
}

/** 🎭 Read the base colour alpha or the green channel of an alpha map. */
export function textureAlpha(texture: THREE.Texture, kind: "map" | "alphaMap"): TextureAlpha | undefined {
  const pixels = alphaChannel(texture, kind);
  if (!pixels) return undefined;
  if (texture.matrixAutoUpdate) texture.updateMatrix();
  const [a, b, , c, d, , x, y] = texture.matrix.elements as unknown as number[];
  const { width, height, data } = pixels;
  const wrapS = wrap(texture.wrapS), wrapT = wrap(texture.wrapT);
  const linear = texture.magFilter !== THREE.NearestFilter;
  const { constant } = pixels;
  const { channel, flipY } = texture;
  const index = (i: number, size: number, mode: TextureWrap) => {
    if (mode === "clamp") return Math.max(0, Math.min(size - 1, i));
    const period = mode === "mirror" ? size * 2 : size;
    const position = ((i % period) + period) % period;
    return position < size ? position : period - position - 1;
  };
  const at = (u: number, v: number) => constant ?? data![index(v, height, wrapT) * width + index(u, width, wrapS)]! / 255;
  const uv = (u: number, v: number): [number, number] => {
    const down = b! * u + d! * v + y!;
    return [a! * u + c! * v + x!, flipY ? 1 - down : down];
  };
  const sampleMapped = (u: number, v: number) => {
    if (!linear) return at(Math.floor(u * width), Math.floor(v * height));
    const px = u * width - 0.5, py = v * height - 0.5;
    const i = Math.floor(px), j = Math.floor(py), dx = px - i, dy = py - j;
    const top = at(i, j), bottom = at(i, j + 1);
    const upper = top + (at(i + 1, j) - top) * dx;
    const lower = bottom + (at(i + 1, j + 1) - bottom) * dx;
    return upper + (lower - upper) * dy;
  };
  const samplingState = [pixels, channel, wrapS, wrapT, linear, flipY, a, b, c, d, x, y];
  const sampler = { channel, width, height, wrapS, wrapT, linear, constant, samplingState, uv, sample: (u: number, v: number) => sampleMapped(...uv(u, v)), sampleMapped };
  ALPHA_SAMPLERS.set(sampler, pixels);
  return sampler;
}

/** 📏 Conservative alpha bounds in transformed, unwrapped texture coordinates. */
export async function alphaBounds(texture: TextureAlpha, slices: Slices): Promise<(u0: number, v0: number, u1: number, v1: number) => readonly [number, number]> {
  if (texture.constant !== undefined) return () => [texture.constant!, texture.constant!];
  const pixels = ALPHA_SAMPLERS.get(texture);
  if (!pixels?.data) return () => [0, 1];
  let index = ALPHA_RANGES.get(pixels);
  if (!index) {
    index = await slices.drain(prepareAlphaRange(pixels.data, pixels.width, pixels.height));
    ALPHA_RANGES.set(pixels, index);
  }
  const range = index;
  const bounds = (a: number, b: number, size: number, mode: TextureWrap): [number, number][] => {
    if (!Number.isFinite(a) || !Number.isFinite(b)) return [[0, size - 1]];
    const offset = texture.linear ? -0.5 : 0;
    const first = Math.floor(Math.min(a, b) * size + offset);
    const last = Math.floor(Math.max(a, b) * size + offset) + Number(texture.linear);
    if (!Number.isSafeInteger(first) || !Number.isSafeInteger(last)) return [[0, size - 1]];
    if (mode === "clamp") return [[Math.max(0, Math.min(size - 1, first)), Math.max(0, Math.min(size - 1, last))]];
    const period = mode === "mirror" ? 2 * size : size;
    if (last - first + 1 >= period) return [[0, size - 1]];
    const result: [number, number][] = [];
    let position = first;
    while (position <= last) {
      const phase = ((position % period) + period) % period;
      const end = Math.min(last, position + size - 1 - (phase % size));
      const from = phase < size ? phase : period - phase - 1;
      const endPhase = phase + end - position;
      const to = endPhase < size ? endPhase : period - endPhase - 1;
      result.push([Math.min(from, to), Math.max(from, to)]);
      position = end + 1;
    }
    return result;
  };
  return (u0, v0, u1, v1) => {
    const xs = bounds(u0, u1, pixels.width, texture.wrapS);
    const ys = bounds(v0, v1, pixels.height, texture.wrapT);
    let min = 255, max = 0;
    for (const [left, right] of xs) for (const [top, bottom] of ys) {
      const found = range.range(left, top, right, bottom);
      min = Math.min(min, found.min);
      max = Math.max(max, found.max);
    }
    return [min / 255, max / 255];
  };
}

type MeanInput = { pixels: TexturePixels; coordinates: Float64Array; indices: Uint32Array | undefined; ranges: readonly { start: number; count: number }[]; matrix: readonly number[]; flipY: boolean; wrapS: TextureWrap; wrapT: TextureWrap };

async function meanOf(input: MeanInput, slices: Slices): Promise<Mean> {
  const { pixels, coordinates, indices, ranges, matrix, flipY, wrapS, wrapT } = input;
  const sampler = await slices.drain(TextureMean.prepare(pixels, wrapS, wrapT));
  const [a, b, , c, d, , x, y] = matrix;
  const corners = [0, 0, 0, 0, 0, 0];
  for (const range of ranges) {
    const stop = range.start + range.count;
    for (let first = range.start; first + 2 < stop; first += 3) {
      if (slices.due()) await slices.pause();
      for (let corner = 0; corner < 3; corner++) {
        const vertex = indices?.[first + corner] ?? first + corner;
        const u = coordinates[vertex * 2]!, v = coordinates[vertex * 2 + 1]!, down = b! * u + d! * v + y!;
        corners[2 * corner] = a! * u + c! * v + x!;
        corners[2 * corner + 1] = flipY ? 1 - down : down;
      }
      sampler.add(...(corners as [number, number, number, number, number, number]));
    }
  }
  return sampler.mean();
}

/** 🧮️ Means of the base colour textures of all primitives; instances of one geometry share them. */
export async function textureMeans(primitives: readonly Primitive[], slices: Slices): Promise<TextureMeans> {
  const means: Mean[][] = [];
  for (const [slot, { object }] of primitives.entries()) {
    if (!isIconMesh(object)) continue;
    const geometry = object.geometry;
    const grouped = Array.isArray(object.material);
    for (const [material, { map }] of ([] as THREE.MeshStandardMaterial[]).concat(object.material as THREE.MeshStandardMaterial).entries()) {
      if (!map) continue;
      if (map.matrixAutoUpdate) map.updateMatrix();
      const coordinates = geometry.getAttribute(map.channel ? `uv${map.channel}` : "uv");
      const index = geometry.getIndex(), position = geometry.getAttribute("position");
      const image = map.image as { data?: unknown; width?: number; height?: number } | undefined;
      const state = [map, map.version, map.source, map.source.version, image, image?.data, image?.width, image?.height, map.channel, map.wrapS, map.wrapT, map.flipY, ...map.matrix.elements, coordinates, coordinates && ("data" in coordinates ? coordinates.data.version : coordinates.version), index, index?.version, position?.count, grouped, geometry.drawRange.start, geometry.drawRange.count, ...geometry.groups.flatMap(group => [group.start, group.count, group.materialIndex])];
      let known = KNOWN.get(geometry);
      if (!known) KNOWN.set(geometry, (known = new Map()));
      const previous = known.get(material);
      if (previous && state.length === previous.state.length && state.every((value, i) => Object.is(value, previous.state[i]))) {
        (means[slot] ??= [])[material] = previous.value;
        continue;
      }
      let pixels: TexturePixels | undefined;
      try { pixels = coordinates && texels(map); } catch { pixels = undefined; }
      let value: Mean;
      if (pixels && coordinates && position) {
        const uv = new Float64Array(coordinates.count * 2);
        for (let i = 0; i < coordinates.count; i++) { uv[i * 2] = coordinates.getX(i); uv[i * 2 + 1] = coordinates.getY(i); }
        const indices = index ? Uint32Array.from({ length: index.count }, (_, i) => index.getX(i)) : undefined;
        const total = index?.count ?? position.count, start = geometry.drawRange.start, end = Math.min(total, start + geometry.drawRange.count);
        const ranges = (grouped ? geometry.groups.filter(group => (group.materialIndex ?? 0) === material) : [{ start: 0, count: total }]).map(range => {
          const first = Math.max(start, range.start), stop = Math.min(end, range.start + range.count);
          return { start: first, count: Math.max(0, stop - first) };
        });
        value = await meanOf({ pixels: { width: pixels.width, height: pixels.height, data: Uint8Array.from(pixels.data) }, coordinates: uv, indices, ranges, matrix: [...map.matrix.elements], flipY: map.flipY, wrapS: wrap(map.wrapS), wrapT: wrap(map.wrapT) }, slices);
      }
      known.set(material, { state, value });
      (means[slot] ??= [])[material] = value;
    }
  }
  return means;
}

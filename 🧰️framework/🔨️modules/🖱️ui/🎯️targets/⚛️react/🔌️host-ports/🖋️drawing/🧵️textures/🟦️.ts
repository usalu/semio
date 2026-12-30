/** 🧵️ The mean colour of every textured primitive of a scene, read once per geometry and texture. */
import * as THREE from "three";
import { isIconMesh } from "../../🧊️scene-objects/🟦️.ts";
import { TextureMean, type TexturePixels, type TextureWrap } from "../../🎨️texture-mean/🟦️.ts";
import type { Primitive } from "../🧊️model/🟦️.ts";
import type { Slices } from "../⏱️slices/🟦️.ts";

/** 🗺️ By primitive slot and material index the linear mean of the base colour texture; untextured places stay empty. */
export type TextureMeans = readonly ((readonly (readonly [number, number, number] | undefined)[]) | undefined)[];

const KNOWN = new WeakMap<THREE.BufferGeometry, Map<string, readonly [number, number, number] | undefined>>();

const wrap = (mode: THREE.Wrapping): TextureWrap => (mode === THREE.RepeatWrapping ? "repeat" : mode === THREE.MirroredRepeatWrapping ? "mirror" : "clamp");

/** 🖼️ The texels of a texture: its data, or its decoded image read back through a canvas. */
function texels({ image }: THREE.Texture): TexturePixels | undefined {
  const { width, height, data } = (image ?? {}) as { width?: number; height?: number; data?: unknown };
  if (!width || !height) return undefined;
  if (data) return (data instanceof Uint8Array || data instanceof Uint8ClampedArray) && data.length === width * height * 4 ? { width, height, data } : undefined;
  if (typeof OffscreenCanvas === "undefined") return undefined;
  const context = new OffscreenCanvas(width, height).getContext("2d", { willReadFrequently: true });
  context?.drawImage(image as CanvasImageSource, 0, 0);
  return context?.getImageData(0, 0, width, height);
}

async function meanOf(geometry: THREE.BufferGeometry, material: number, texture: THREE.Texture, slices: Slices): Promise<readonly [number, number, number] | undefined> {
  const coordinates = geometry.getAttribute(texture.channel ? `uv${texture.channel}` : "uv");
  const pixels = coordinates && texels(texture);
  if (!pixels) return undefined;
  const sampler = await slices.drain(TextureMean.prepare(pixels, wrap(texture.wrapS), wrap(texture.wrapT)));
  if (texture.matrixAutoUpdate) texture.updateMatrix();
  const [a, b, , c, d, , x, y] = texture.matrix.elements as unknown as number[];
  const index = geometry.getIndex();
  const total = index?.count ?? geometry.getAttribute("position").count;
  const ranges = geometry.groups.length ? geometry.groups.filter((group) => (group.materialIndex ?? 0) === material) : [{ start: 0, count: total }];
  const corners = [0, 0, 0, 0, 0, 0];
  for (const range of ranges) {
    const stop = Math.min(total, range.start + range.count);
    for (let first = range.start; first + 2 < stop; first += 3) {
      if (slices.due()) await slices.pause();
      for (let corner = 0; corner < 3; corner++) {
        const vertex = index?.getX(first + corner) ?? first + corner;
        const u = coordinates.getX(vertex), v = coordinates.getY(vertex), down = b! * u + d! * v + y!;
        corners[2 * corner] = a! * u + c! * v + x!;
        corners[2 * corner + 1] = texture.flipY ? 1 - down : down;
      }
      sampler.add(...(corners as [number, number, number, number, number, number]));
    }
  }
  return sampler.mean();
}

/** 🧮️ Means of the base colour textures of all primitives; instances of one geometry share them. */
export async function textureMeans(primitives: readonly Primitive[], slices: Slices): Promise<TextureMeans> {
  const means: (readonly [number, number, number] | undefined)[][] = [];
  for (const [slot, { object }] of primitives.entries()) {
    if (!(isIconMesh(object))) continue;
    const geometry = object.geometry as THREE.BufferGeometry;
    for (const [material, { map }] of ([] as THREE.MeshStandardMaterial[]).concat(object.material as THREE.MeshStandardMaterial).entries()) {
      if (!map) continue;
      let known = KNOWN.get(geometry);
      if (!known) KNOWN.set(geometry, (known = new Map()));
      const key = `${material}|${map.uuid}|${map.version}`;
      if (!known.has(key)) known.set(key, await meanOf(geometry, material, map, slices));
      (means[slot] ??= [])[material] = known.get(key);
    }
  }
  return means;
}

//! 🧊️ A cooperative estimate of shared Three.js resources in decoded models.
import type * as THREE from "three";
import type { Slices } from "../../🖋️drawing/⏱️slices/🟦️.ts";

type Attribute = THREE.BufferAttribute | THREE.InterleavedBufferAttribute;
type ImageLike = { data?: unknown; width?: number; height?: number; depth?: number };

/** 📏️ Counts each shared backing buffer and texture once; returns over the limit as soon as it is exceeded. */
export async function estimateModelBytes(roots: readonly THREE.Object3D[], limit: number, slices: Slices): Promise<number> {
  const ceiling = Number.isFinite(limit) ? Math.max(0, Math.min(Math.floor(limit), Number.MAX_SAFE_INTEGER - 1)) : Number.MAX_SAFE_INTEGER - 1;
  const buffers = new Set<ArrayBufferLike>();
  const geometries = new Set<THREE.BufferGeometry>();
  const textures = new Set<THREE.Texture>();
  const materials = new Set<THREE.Material>();
  const objects = new Set<THREE.Object3D>();
  let bytes = 0;
  const add = (value: number): void => {
    const rounded = Math.ceil(value);
    bytes = !Number.isSafeInteger(rounded) || rounded < 0 || rounded > ceiling - bytes ? ceiling + 1 : bytes + rounded;
  };
  const buffer = (value: unknown): boolean => {
    const backing = ArrayBuffer.isView(value) ? value.buffer : value instanceof ArrayBuffer ? value : undefined;
    if (!backing) return false;
    if (!buffers.has(backing)) { buffers.add(backing); add(backing.byteLength); }
    return true;
  };
  const attribute = (value: Attribute | undefined): void => {
    if (!value) return;
    if ("isInterleavedBufferAttribute" in value && value.isInterleavedBufferAttribute) buffer(value.data.array);
    else if ("array" in value) buffer(value.array);
  };
  function* geometry(value: THREE.BufferGeometry): Generator<void> {
    if (geometries.has(value)) return;
    geometries.add(value);
    attribute(value.index ?? undefined);
    yield;
    if (bytes > ceiling) return;
    attribute(value.indirect ?? undefined);
    yield;
    if (bytes > ceiling) return;
    for (const key in value.attributes) { attribute(value.attributes[key]); yield; if (bytes > ceiling) return; }
    for (const entries of Object.values(value.morphAttributes)) {
      for (const entry of entries ?? []) { attribute(entry); yield; if (bytes > ceiling) return; }
    }
  }
  function* image(value: unknown, dimensions: boolean): Generator<void> {
    const pending: unknown[] = [value];
    const arrays = new Set<object>();
    while (pending.length && bytes <= ceiling) {
      const next = pending.pop();
      if (!next) { yield; continue; }
      if (Array.isArray(next)) {
        if (!arrays.has(next)) { arrays.add(next); for (const item of next) { pending.push(item); yield; } }
      } else if (buffer(next)) {
        yield;
      } else if (typeof next === "object") {
        const row = next as ImageLike;
        if (!buffer(row.data) && dimensions) {
          const width = row.width ?? NaN, height = row.height ?? NaN, depth = row.depth ?? 1;
          if (!Number.isFinite(width) || !Number.isFinite(height) || !Number.isFinite(depth) || width < 0 || height < 0 || depth <= 0) add(ceiling + 1);
          else add(Math.ceil(width) * Math.ceil(height) * Math.ceil(depth) * 4);
        }
        yield;
      }
    }
  }
  function* texture(value: THREE.Texture): Generator<void> {
    if (textures.has(value)) return;
    textures.add(value);
    for (const mip of value.mipmaps) { yield* image(mip, false); if (bytes > ceiling) return; }
    yield* image(value.image, value.mipmaps.length === 0);
  }
  function* uniforms(value: unknown): Generator<void> {
    const seen = new Set<object>();
    const stack: object[] = [];
    if (value && typeof value === "object") stack.push(value);
    while (stack.length) {
      const next = stack.pop()!;
      if (seen.has(next) || ArrayBuffer.isView(next) || next instanceof ArrayBuffer) continue;
      seen.add(next);
      if ((next as THREE.Texture).isTexture) { yield* texture(next as THREE.Texture); if (bytes > ceiling) return; continue; }
      for (const key in next) {
        if (Object.prototype.hasOwnProperty.call(next, key)) {
          const child = (next as Record<string, unknown>)[key];
          if (child && typeof child === "object") stack.push(child);
        }
        yield;
      }
    }
  }
  function* material(value: THREE.Material): Generator<void> {
    if (materials.has(value)) return;
    materials.add(value);
    for (const key in value) {
      if (!Object.prototype.hasOwnProperty.call(value, key)) continue;
      const property = (value as unknown as Record<string, unknown>)[key];
      if (property && typeof property === "object" && (property as THREE.Texture).isTexture) yield* texture(property as THREE.Texture);
      else if (key === "uniforms") yield* uniforms(property);
      yield;
      if (bytes > ceiling) return;
    }
  }
  function* scan(): Generator<void, number> {
    const stack: { nodes: readonly THREE.Object3D[]; index: number }[] = [{ nodes: roots, index: 0 }];
    while (stack.length && bytes <= ceiling) {
      const frame = stack[stack.length - 1];
      if (frame.index >= frame.nodes.length) { stack.pop(); continue; }
      const node = frame.nodes[frame.index++];
      if (!node || objects.has(node)) { yield; continue; }
      objects.add(node);
      const drawable = node as THREE.Mesh;
      if (drawable.geometry?.isBufferGeometry) yield* geometry(drawable.geometry);
      if (bytes > ceiling) break;
      if ((node as THREE.InstancedMesh).isInstancedMesh) {
        const instanced = node as THREE.InstancedMesh;
        attribute(instanced.instanceMatrix);
        yield;
        if (bytes > ceiling) break;
        attribute(instanced.instanceColor ?? undefined);
        yield;
        if (bytes > ceiling) break;
        if (instanced.morphTexture) yield* texture(instanced.morphTexture);
      }
      if (bytes > ceiling) break;
      const values = drawable.material ? (Array.isArray(drawable.material) ? drawable.material : [drawable.material]) : [];
      for (const value of values) { yield* material(value); if (bytes > ceiling) break; }
      if (node.children.length) stack.push({ nodes: node.children, index: 0 });
      yield;
    }
    return bytes;
  }
  await slices.pause();
  const cursor = scan();
  let step = cursor.next();
  while (!step.done) {
    if (slices.due()) await slices.pause();
    step = cursor.next();
  }
  return step.value;
}

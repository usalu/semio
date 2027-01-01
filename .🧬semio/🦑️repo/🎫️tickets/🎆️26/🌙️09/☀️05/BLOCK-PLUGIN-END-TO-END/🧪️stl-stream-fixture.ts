import assert from "node:assert/strict";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { STLExporter } from "three/examples/jsm/exporters/STLExporter.js";
import { STLLoader } from "three/examples/jsm/loaders/STLLoader.js";

export const DECOY_FACES = 12_000;
export const SELECTED = [[7, 11, 13], [9, 11, 13], [7, 14, 13]] as const;
export const DECOY = [[0, 0, 0], [1, 0, 0], [0, 1, 0]] as const;
const exact = (bytes: Uint8Array) => bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength) as ArrayBuffer;

export function indexedFixtureGlb(): Uint8Array {
  const vertices = [...DECOY, ...SELECTED].flat();
  const count = (DECOY_FACES + 1) * 3;
  const bin = Buffer.alloc(vertices.length * 4 + count * 2 + 2);
  vertices.forEach((v, i) => bin.writeFloatLE(v, i * 4));
  const offset = vertices.length * 4;
  for (let i = 0; i < DECOY_FACES; i++) for (let j = 0; j < 3; j++) bin.writeUInt16LE(j, offset + (i * 3 + j) * 2);
  for (let j = 0; j < 3; j++) bin.writeUInt16LE(j + 3, offset + (DECOY_FACES * 3 + j) * 2);
  const model = { asset: { version: "2.0" }, scene: 0, scenes: [{ nodes: [0] }], nodes: [{ mesh: 0 }], meshes: [{ primitives: [{ attributes: { POSITION: 0 }, indices: 1 }] }], buffers: [{ byteLength: bin.length }], bufferViews: [{ buffer: 0, byteOffset: 0, byteLength: offset, target: 34962 }, { buffer: 0, byteOffset: offset, byteLength: count * 2, target: 34963 }], accessors: [{ bufferView: 0, componentType: 5126, count: 6, type: "VEC3", min: [0, 0, 0], max: [9, 14, 13] }, { bufferView: 1, componentType: 5123, count, type: "SCALAR" }] };
  const json = Buffer.from(JSON.stringify(model)); const padded = Buffer.alloc(Math.ceil(json.length / 4) * 4, 32); json.copy(padded);
  const out = Buffer.alloc(28 + padded.length + bin.length); out.write("glTF"); out.writeUInt32LE(2, 4); out.writeUInt32LE(out.length, 8); out.writeUInt32LE(padded.length, 12); out.write("JSON", 16); padded.copy(out, 20); const at = 20 + padded.length; out.writeUInt32LE(bin.length, at); out.write("BIN\0", at + 4); bin.copy(out, at + 8); return out;
}

export async function assertIndexedFixture(bytes: Uint8Array): Promise<void> {
  assert.ok(bytes.length > 65_536); const scene = (await new GLTFLoader().parseAsync(exact(bytes), "")).scene;
  let faces = 0, selected = 0; scene.traverse((node: any) => { if (!node.isMesh) return; const g = node.geometry, p = g.getAttribute("position"), idx = g.getIndex(); assert.ok(idx); faces += idx.count / 3; for (let i = 0; i < idx.count; i += 3) { const points = [0,1,2].map(j => { const k = idx.getX(i+j); return [p.getX(k),p.getY(k),p.getZ(k)]; }); if (JSON.stringify(points) === JSON.stringify(SELECTED)) selected++; } });
  assert.equal(faces, DECOY_FACES + 1); assert.equal(selected, 1);
}

/** Verifies binary STL triangles in world units; scale accounts for exporter units. */
export function assertStreamedStl(bytes: Uint8Array, scale = 1): void {
  const view = new DataView(exact(bytes)); assert.ok(bytes.length > 262_144); assert.equal(view.getUint32(80, true), DECOY_FACES + 1); assert.equal(bytes.length, 84 + 50 * (DECOY_FACES + 1));
  const pos = new STLLoader().parse(exact(bytes)).getAttribute("position"); assert.equal(pos.count, 3 * (DECOY_FACES + 1)); let selected = 0;
  for (let i = 0; i < pos.count; i += 3) { const match = SELECTED.every((v, j) => v.every((n, k) => Math.abs(pos.getComponent(i+j, k) - n * scale) < 1e-4)); if (match) selected++; }
  assert.equal(selected, 1);
}

if (import.meta.main) { const glb = indexedFixtureGlb(); await assertIndexedFixture(glb); const scene = (await new GLTFLoader().parseAsync(exact(glb), "")).scene; const stl = new STLExporter().parse(scene, { binary: true }); assertStreamedStl(new Uint8Array(stl.buffer, stl.byteOffset, stl.byteLength)); console.log(`indexed GLB ${glb.length} bytes; ${DECOY_FACES + 1} triangles; expected STL ${84 + 50 * (DECOY_FACES + 1)} bytes`); }

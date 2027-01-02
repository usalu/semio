/** 🧵️ Resolves texture alpha into bounded drawing fragments without changing the source model. */
import * as THREE from "three";
import { MeshTopologyBuilder } from "../../🕸️mesh-topology/🟦️.ts";
import type { Body, DrawingModel, Primitive } from "../🧊️model/🟦️.ts";
import type { Slices } from "../⏱️slices/🟦️.ts";
import { textureAlpha, type TextureAlpha } from "./🟦️.ts";

const MAX_DIVISIONS = 32;
const MAX_FRAGMENTS = 500_000;
const TOPOLOGY_BUDGET = 1024;
type Point = [number, number, number];
type UV = [number, number];
type Sampler = { alpha: TextureAlpha; uv: THREE.BufferAttribute | THREE.InterleavedBufferAttribute };
type Surface = { opacity: number; threshold: number; transparent: boolean; samplers: Sampler[]; variable: boolean };

function surface(primitive: Primitive, materialIndex: number): Surface {
  const mesh = primitive.object as THREE.Mesh;
  const source = mesh.material;
  const material = (Array.isArray(source) ? source[materialIndex] : source) as THREE.MeshStandardMaterial | undefined;
  if (!material) throw new Error("drawing.coverage.material-missing");
  const opacity = Math.max(0, Math.min(1, material.opacity));
  const threshold = material.alphaTest;
  const samplers: Sampler[] = [];
  if (!material.transparent && threshold <= 0) return { opacity, threshold, transparent: false, samplers, variable: false };
  for (const [texture, kind] of [[material.map, "map"], [material.alphaMap, "alphaMap"]] as const) {
    if (!texture) continue;
    const alpha = textureAlpha(texture, kind);
    if (!alpha) throw new Error("drawing.coverage.texture-unreadable");
    const uv = mesh.geometry.getAttribute(alpha.channel ? `uv${alpha.channel}` : "uv");
    if (!uv && alpha.constant === undefined) throw new Error("drawing.coverage.uv-missing");
    if (uv) samplers.push({ alpha, uv });
    else samplers.push({ alpha, uv: new THREE.Float32BufferAttribute([], 2) });
  }
  return { opacity, threshold, transparent: material.transparent, samplers, variable: samplers.some(({ alpha }) => alpha.constant === undefined) };
}

function alphaAt(surface: Surface, values: readonly UV[]): number {
  let alpha = surface.opacity;
  for (let i = 0; i < surface.samplers.length; i++) {
    const sampler = surface.samplers[i]!.alpha, uv = values[i]!;
    alpha *= sampler.constant ?? sampler.sample(uv[0], uv[1]);
  }
  if (alpha < surface.threshold) return 0;
  return surface.transparent ? Math.round(alpha * 255) / 255 : 1;
}

/** 🎭️ Clips away sampled stencil holes and assigns bounded blended coverage to the resulting facets. */
export async function surfaceCoverage(model: DrawingModel, primitives: readonly Primitive[], slices: Slices): Promise<DrawingModel> {
  slices.signal?.throwIfAborted();
  const surfaces = new Map<string, Surface>();
  const forFace = (face: number) => {
    const slot = model.slots[face]!, material = model.materials[face]!, key = `${slot}:${material}`;
    let found = surfaces.get(key);
    if (!found) { found = surface(primitives[slot]!, material); surfaces.set(key, found); }
    return found;
  };
  let needsCoverage = false;
  for (let face = 0; face < model.count; face++) {
    if (slices.due()) await slices.pause();
    const item = forFace(face);
    const alpha = item.samplers.reduce((value, { alpha }) => value * (alpha.constant ?? 1), item.opacity);
    if ((item.variable && (item.transparent || item.threshold > 0)) || alpha < item.threshold || (item.transparent && item.samplers.length > 0 && alpha !== item.opacity)) { needsCoverage = true; break; }
  }
  if (!needsCoverage) return model;
  const basis = model.textureBasis;
  if (!basis) throw new Error("drawing.coverage.source-missing");
  const owners = new Int32Array(model.count).fill(-1);
  model.bodies.forEach((body, index) => body.faces.forEach(face => { owners[face] = index; }));
  const builders = model.bodies.map(() => ({ builder: new MeshTopologyBuilder(), faces: [] as number[] }));
  const corners: number[] = [], normals: number[] = [], slots: number[] = [], materials: number[] = [], opacities: number[] = [], sources: number[] = [], crossed: number[] = [];
  const tints: DrawingModel["tints"] = [];
  let visited = 0;
  const p = (array: Float64Array, offset: number): THREE.Vector3 => new THREE.Vector3(array[offset]!, array[offset + 1]!, array[offset + 2]!);
  for (let face = 0; face < model.count; face++) {
    if (slices.due()) await slices.pause();
    const item = forFace(face), original = basis.sources?.[face] ?? face;
    const originalPoints = [p(basis.corners, original * 9), p(basis.corners, original * 9 + 3), p(basis.corners, original * 9 + 6)] as const;
    const points = [p(model.corners, face * 9), p(model.corners, face * 9 + 3), p(model.corners, face * 9 + 6)] as const;
    const weights = points.map(point => THREE.Triangle.getBarycoord(point, ...originalPoints, new THREE.Vector3()));
    if (weights.some(weight => weight === null)) throw new Error("drawing.coverage.degenerate-source");
    const uv = item.samplers.map(({ alpha, uv }) => points.map((_, corner): UV => {
      if (alpha.constant !== undefined) return [0, 0];
      const w = weights[corner]!;
      const indices = [basis.indices[original * 3]!, basis.indices[original * 3 + 1]!, basis.indices[original * 3 + 2]!];
      return [indices.reduce((v, index, i) => v + uv.getX(index) * w.getComponent(i), 0), indices.reduce((v, index, i) => v + uv.getY(index) * w.getComponent(i), 0)];
    }));
    let extent = 1;
    for (let i = 0; i < item.samplers.length; i++) {
      const alpha = item.samplers[i]!.alpha;
      if (alpha.constant !== undefined) continue;
      const mapped = uv[i]!.map(([u, v]) => alpha.uv(u, v));
      extent = Math.max(extent, (Math.max(...mapped.map(p => p[0])) - Math.min(...mapped.map(p => p[0]))) * alpha.width * 2,
        (Math.max(...mapped.map(p => p[1])) - Math.min(...mapped.map(p => p[1]))) * alpha.height * 2);
    }
    const divisions = Math.min(MAX_DIVISIONS, Math.max(1, Math.ceil(extent)));
    visited += divisions * divisions;
    if (visited > MAX_FRAGMENTS) throw new Error("drawing.coverage.fragment-limit");
    const at = (u: number, v: number): THREE.Vector3 => points[0].clone().multiplyScalar(1 - u - v).addScaledVector(points[1], u).addScaledVector(points[2], v);
    const emit = (a: UV, b: UV, c: UV) => {
      const samples = [[2/3,1/6,1/6], [1/6,2/3,1/6], [1/6,1/6,2/3]] as const;
      let coverage = 0, accepted = 0;
      for (const weights of samples) {
        const u = a[0]*weights[0]+b[0]*weights[1]+c[0]*weights[2], v = a[1]*weights[0]+b[1]*weights[1]+c[1]*weights[2];
        const alpha = alphaAt(item, uv.map(values => [values[0]![0]*(1-u-v)+values[1]![0]*u+values[2]![0]*v, values[0]![1]*(1-u-v)+values[1]![1]*u+values[2]![1]*v]));
        coverage += alpha;
        if (alpha > 0) accepted++;
      }
      coverage = item.threshold > 0 ? (accepted >= 2 ? coverage / accepted : 0) : coverage / samples.length;
      if (coverage <= 0) return;
      const triangle = [at(...a), at(...b), at(...c)].map(value => value.toArray() as Point) as [Point, Point, Point];
      const owner = owners[face]!, body = builders[owner];
      if (!body) throw new Error("drawing.coverage.body-missing");
      const next = slots.length;
      body.builder.add(triangle); body.faces.push(next);
      for (const point of triangle) corners.push(...point);
      normals.push(...model.normals.subarray(face*3, face*3+3));
      slots.push(model.slots[face]!); materials.push(model.materials[face]!); opacities.push(coverage); sources.push(original);
      if (model.section) crossed.push(model.section.crossed[face]!);
      tints[next] = model.tints[face];
    };
    for (let i = 0; i < divisions; i++) for (let j = 0; j < divisions - i; j++) {
      if (slices.due()) await slices.pause();
      const n = divisions, a: UV = [i/n,j/n], b: UV = [(i+1)/n,j/n], c: UV = [i/n,(j+1)/n];
      emit(a,b,c);
      if (i+j+1 < n) emit(b,[(i+1)/n,(j+1)/n],c);
    }
  }
  const bodies: Body[] = [];
  for (const { builder, faces } of builders) {
    let topology = builder.step(TOPOLOGY_BUDGET);
    while (!topology) { await slices.tick(); topology = builder.step(TOPOLOGY_BUDGET); }
    bodies.push({ topology, faces: Int32Array.from(faces) });
  }
  slices.signal?.throwIfAborted();
  return { ...model, count: slots.length, corners: Float64Array.from(corners), normals: Float64Array.from(normals), slots: Int32Array.from(slots), materials: Int32Array.from(materials), tints, bodies, faceOpacities: opacities, contacts: undefined,
    textureBasis: { ...basis, sources: Int32Array.from(sources) }, section: model.section && { ...model.section, crossed: Uint8Array.from(crossed) } };
}

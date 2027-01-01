/** 🧬️ Clips visual facets to their sampled material alpha after any geometric section. */
import type * as THREE from "three";
import { iconMaskFade } from "../../🎨️material/mask-fade.ts";
import { Floats, Ints } from "../../🧺️flat-lists/🟦️.ts";
import { MeshTopologyBuilder } from "../../🕸️mesh-topology/🟦️.ts";
import { isIconMesh } from "../../🧊️scene-objects/🟦️.ts";
import type { Body, DrawingModel, Primitive } from "../🧊️model/🟦️.ts";
import type { Slices } from "../⏱️slices/🟦️.ts";
import { clipAlphaRange, clipAlphaTriangle, clipFilteredAlpha, type AlphaFragment, type Barycentric, type Uv } from "./alpha-coverage.ts";
import { adaptiveAlphaMask, type AlphaField } from "./alpha-adaptive.ts";
import { alphaBounds, textureAlpha, type TextureAlpha } from "./🟦️.ts";

type Triangle = readonly [Barycentric, Barycentric, Barycentric];
type Attribute = THREE.BufferAttribute | THREE.InterleavedBufferAttribute;
type Coverage = { opacity: number; cutoff: number; blend: boolean; color?: Attribute; unreadable: boolean; maps: { texture: TextureAlpha; uv: Attribute }[] };
type CoverageInputs = { appearances: readonly (readonly (Coverage | undefined)[])[]; state: readonly unknown[] };
const COVERED = new WeakMap<DrawingModel, { state: readonly unknown[]; model: DrawingModel }>();
const UNIT: Triangle = [[1, 0, 0], [0, 1, 0], [0, 0, 1]];
const corners = [0, 1, 2] as const;
const pixelBudget = 4096;

function interpolate(weights: Barycentric, positions: Float64Array, start: number, axis: number): number {
  return weights[0] * positions[start + axis]! + weights[1] * positions[start + 3 + axis]! + weights[2] * positions[start + 6 + axis]!;
}

function sectionWeights(model: DrawingModel, face: number, source: number): Triangle {
  const basis = model.textureBasis!;
  if (!basis.sources) return UNIT;
  const normal = model.normals.subarray(face * 3, face * 3 + 3);
  const omit = corners.reduce((best, axis) => Math.abs(normal[axis]!) > Math.abs(normal[best]!) ? axis : best, 0);
  const [x, y] = corners.filter(axis => axis !== omit) as [number, number];
  const base = source * 9;
  const ox = basis.corners[base + x]!, oy = basis.corners[base + y]!;
  const bx = basis.corners[base + 3 + x]! - ox, by = basis.corners[base + 3 + y]! - oy;
  const cx = basis.corners[base + 6 + x]! - ox, cy = basis.corners[base + 6 + y]! - oy;
  const determinant = bx * cy - by * cx;
  return corners.map(corner => {
    const dx = model.corners[face * 9 + corner * 3 + x]! - ox;
    const dy = model.corners[face * 9 + corner * 3 + y]! - oy;
    const b = (dx * cy - dy * cx) / determinant, c = (bx * dy - by * dx) / determinant;
    return [1 - b - c, b, c];
  }) as unknown as Triangle;
}

function attributeState(attribute: Attribute): readonly unknown[] {
  const values = [attribute, attribute.array, attribute.count, attribute.itemSize, attribute.normalized];
  return "data" in attribute
    ? [...values, attribute.offset, attribute.data.stride, attribute.data.version]
    : [...values, attribute.version];
}

function materialsOf(primitive: Primitive, alpha: (texture: THREE.Texture, kind: "map" | "alphaMap") => TextureAlpha | undefined): (Coverage | undefined)[] {
  if (!isIconMesh(primitive.object)) return [];
  const { material, geometry } = primitive.object;
  const colorAttribute = geometry.getAttribute("color");
  return (Array.isArray(material) ? material : [material]).map(value => {
    const cutoff = value.alphaTest;
    const blend = value.transparent && !iconMaskFade.has(value);
    if (!blend && !(cutoff > 0)) return undefined;
    const opacity = Math.max(0, Math.min(1, value.opacity));
    const { map, alphaMap } = value as THREE.MeshBasicMaterial;
    const maps: Coverage["maps"] = [];
    let unreadable = false;
    for (const [image, kind] of [[map, "map"], [alphaMap, "alphaMap"]] as const) {
      if (!image) continue;
      const uv = geometry.getAttribute(image.channel ? `uv${image.channel}` : "uv");
      if (!uv) continue;
      const texture = alpha(image, kind);
      if (!texture) unreadable = true;
      else if (texture.constant !== 1) maps.push({ texture, uv });
    }
    const color = colorAttribute?.itemSize === 4 && value.vertexColors ? colorAttribute : undefined;
    return maps.length || unreadable || color || opacity < cutoff || blend && opacity === 0
      ? { opacity, cutoff, blend, color, unreadable, maps } : undefined;
  });
}

function readCoverageInputs(primitives: readonly Primitive[]): CoverageInputs {
  const maps = new Map<THREE.Texture, TextureAlpha | undefined>(), alphaMaps = new Map<THREE.Texture, TextureAlpha | undefined>();
  const alpha = (texture: THREE.Texture, kind: "map" | "alphaMap") => {
    const cached = kind === "map" ? maps : alphaMaps;
    if (!cached.has(texture)) cached.set(texture, textureAlpha(texture, kind));
    return cached.get(texture);
  };
  const state: unknown[] = [];
  const appearances = primitives.map((primitive, slot) => {
    const materials = materialsOf(primitive, alpha);
    for (const [index, material] of materials.entries()) {
      if (!material) continue;
      const { opacity, cutoff, blend, color, unreadable, maps } = material;
      state.push(slot, index, primitive.object.geometry, opacity, cutoff, blend, unreadable, color !== undefined, maps.length);
      if (color) state.push(...attributeState(color));
      for (const { texture, uv } of maps) state.push(...texture.samplingState, ...attributeState(uv));
    }
    return materials;
  });
  return { appearances, state };
}

function sameState(previous: readonly unknown[], current: readonly unknown[]): boolean {
  return previous.length === current.length && previous.every((value, index) => Object.is(value, current[index]));
}

function periodicUv(coordinates: readonly [Uv, Uv, Uv], texture: TextureAlpha): readonly [Uv, Uv, Uv] {
  const offset = (axis: 0 | 1) => {
    const wrap = axis === 0 ? texture.wrapS : texture.wrapT;
    if (wrap === "clamp") return 0;
    const period = wrap === "mirror" ? 2 : 1;
    return period * Math.floor(Math.min(...coordinates.map(point => point[axis])) / period);
  };
  const offsetU = offset(0), offsetV = offset(1);
  return coordinates.map(([u, v]) => [u - offsetU, v - offsetV]) as unknown as [Uv, Uv, Uv];
}

function grid(uv: readonly [Uv, Uv, Uv], texture: TextureAlpha, maximumCells: number) {
  const limits = (axis: 0 | 1) => {
    const wrap = axis === 0 ? texture.wrapS : texture.wrapT;
    const values = uv.map(point => wrap === "clamp" ? Math.min(1, Math.max(0, point[axis])) : point[axis]);
    return [Math.min(...values), Math.max(...values)] as const;
  };
  const columns = limits(0), rows = limits(1);
  const spanU = Math.min(Number.MAX_VALUE, columns[1] - columns[0]), spanV = Math.min(Number.MAX_VALUE, rows[1] - rows[0]);
  const count = ([lo, hi]: readonly [number, number], size: number) => Math.floor(hi * size) - Math.floor(lo * size) + 1;
  const detail = texture.linear ? 2 : 1;
  const fullWidth = texture.width * detail, fullHeight = texture.height * detail;
  if (count(columns, fullWidth) * count(rows, fullHeight) <= maximumCells) {
    return { uv, width: fullWidth, height: fullHeight, sample: texture.sampleMapped, reduced: false };
  }
  const limit = Math.max(2, Math.floor(Math.sqrt(maximumCells)) - 2);
  const width = Math.min(fullWidth, Math.max(1, Math.floor(limit / Math.max(spanU, 1e-12))));
  const height = Math.min(fullHeight, Math.max(1, Math.floor(limit / Math.max(spanV, 1e-12))));
  const scaleU = Math.max(1, spanU / limit), scaleV = Math.max(1, spanV / limit);
  return { uv: uv.map(([u, v]) => [u / scaleU, v / scaleV]) as unknown as [Uv, Uv, Uv], width, height,
    sample: (u: number, v: number) => texture.sampleMapped(u * scaleU, v * scaleV), reduced: true };
}

const FILTERED_CELL = 2;

function filteredCell({ width, height, sample }: ReturnType<typeof grid>, u: number, v: number): number {
  const center = sample(u, v), dx = .5 / width, dy = .5 / height;
  const uniform = sample(u - dx, v - dy) === center && sample(u + dx, v - dy) === center
    && sample(u - dx, v + dy) === center && sample(u + dx, v + dy) === center;
  return uniform ? center : FILTERED_CELL;
}

function uvAt(point: Barycentric, uv: readonly [Uv, Uv, Uv], axis: 0 | 1): number {
  return point[0] * uv[0][axis] + point[1] * uv[1][axis] + point[2] * uv[2][axis];
}

function* blendedCoverage(vertices: Barycentric[], alpha: (point: Barycentric) => number, bands: number): Generator<AlphaFragment> {
  const alphas = vertices.map(alpha);
  const minimum = Math.max(0, Math.min(...alphas)), maximum = Math.min(1, Math.max(...alphas));
  if (!(maximum > 0)) return;
  if (minimum === maximum) {
    yield { vertices, opacity: maximum };
    return;
  }
  const first = Math.floor(minimum * bands), last = Math.min(bands - 1, Math.ceil(maximum * bands) - 1);
  for (let band = first; band <= last; band++) {
    const low = band / bands, high = (band + 1) / bands;
    const shape = clipAlphaRange(vertices, alpha, low, high);
    if (shape.length) yield { vertices: shape, opacity: (Math.max(low, minimum) + Math.min(high, maximum)) / 2 };
  }
}

async function coverFace(model: DrawingModel, face: number, coverage: Coverage, slices: Slices, onApproximation: () => void): Promise<AlphaFragment[]> {
  if (coverage.unreadable) onApproximation();
  const { textureBasis } = model;
  const source = textureBasis?.sources?.[face] ?? face;
  const section = textureBasis ? sectionWeights(model, face, source) : UNIT;
  let baseOpacity = coverage.opacity;
  const grids = coverage.maps.filter(({ texture }) => texture.constant === undefined).length;
  const cellsPerGrid = grids > 1 ? Math.floor(pixelBudget ** (1 / grids)) : pixelBudget;
  const prepared: { texture: TextureAlpha; uv: readonly [Uv, Uv, Uv]; sampled: ReturnType<typeof grid> }[] = [];
  for (const { texture, uv: attribute } of coverage.maps) {
    if (!textureBasis || textureBasis.indices[3 * source]! < 0) continue;
    if (texture.constant !== undefined) {
      baseOpacity *= texture.constant;
      continue;
    }
    const coords = corners.map(corner => {
      const index = textureBasis.indices[3 * source + corner]!;
      return texture.uv(attribute.getX(index), attribute.getY(index));
    }) as unknown as [Uv, Uv, Uv];
    if (coords.some(point => point.some(value => !Number.isFinite(value)))) continue;
    const uv = periodicUv(coords, texture);
    if (uv.some(point => point.some(value => !Number.isFinite(value)))) continue;
    prepared.push({ texture, uv, sampled: grid(uv, texture, cellsPerGrid) });
  }
  const { color } = coverage;
  const values = color && textureBasis && textureBasis.indices[3 * source]! >= 0
    ? corners.map(corner => Math.min(1, Math.max(0, color.getW(textureBasis.indices[3 * source + corner]!))))
    : [1, 1, 1];
  if (values.some(value => !Number.isFinite(value))) return [];
  const constant = values.every(value => value === values[0]);
  const vertexAt = (point: Barycentric) => constant ? values[0]! : point[0] * values[0]! + point[1] * values[1]! + point[2] * values[2]!;

  const reduced = prepared.some(({ sampled }) => sampled.reduced);
  if (!coverage.blend && coverage.cutoff > 0 && reduced) {
    const fields: AlphaField[] = [];
    for (const { texture, uv } of prepared) {
      const { width, height, linear, wrapS, wrapT, sampleMapped: sample } = texture;
      fields.push({ uv, width, height, linear, wrapS, wrapT, sample, bounds: await alphaBounds(texture, slices) });
    }
    const retained = await adaptiveAlphaMask(section, fields, point => baseOpacity * vertexAt(point), coverage.cutoff, slices);
    if (retained) return retained.map(vertices => ({ vertices, opacity: 1 }));
  }
  if (reduced) onApproximation();

  type Patch = AlphaFragment & { filtered: number };
  let pass: Patch[] = [{ vertices: [...section], opacity: baseOpacity, filtered: 0 }];
  const evaluators: ((point: Barycentric) => number)[] = [];
  for (const { texture, sampled } of prepared) {
    const refine = texture.linear && coverage.cutoff > 0;
    const flag = refine ? 1 << evaluators.length : 0;
    if (refine) evaluators.push(point => sampled.sample(uvAt(point, sampled.uv, 0), uvAt(point, sampled.uv, 1)));
    const sample = refine ? (u: number, v: number) => filteredCell(sampled, u, v) : sampled.sample;
    const next: Patch[] = [];
    for (const { vertices, opacity, filtered } of pass) {
      if (!(opacity > 0) || opacity < coverage.cutoff) continue;
      for (const cell of clipAlphaTriangle(sampled.uv, sampled.width, sampled.height, sample, texture.wrapS, texture.wrapT,
        vertices, (value) => value !== FILTERED_CELL)) {
        if (slices.due()) await slices.pause();
        if (!cell) continue;
        if (cell.opacity === FILTERED_CELL) next.push({ vertices: cell.vertices, opacity, filtered: filtered | flag });
        else if (cell.opacity * opacity >= coverage.cutoff) next.push({ vertices: cell.vertices, opacity: cell.opacity * opacity, filtered });
      }
    }
    pass = next;
  }
  const bands = Math.min(32, Math.max(1, Math.floor(pixelBudget / Math.max(1, pass.length))));
  const depth = Math.max(0, Math.min(4, Math.floor(Math.log(pixelBudget / Math.max(1, pass.length)) / Math.log(4))));
  const visible: AlphaFragment[] = [];
  for (const { vertices, opacity, filtered } of pass) {
    if (slices.due()) await slices.pause();
    if (constant && !filtered) {
      const combined = opacity * values[0]!;
      if (combined >= coverage.cutoff && (!coverage.blend || combined > 0)) visible.push({ vertices, opacity: combined });
      continue;
    }
    const at = (point: Barycentric) => {
      let value = opacity * vertexAt(point);
      for (const [index, evaluate] of evaluators.entries()) if (filtered & (1 << index)) value *= evaluate(point);
      return value;
    };
    const regions = filtered ? clipFilteredAlpha(vertices, at, coverage.cutoff, depth) : [clipAlphaRange(vertices, at, coverage.cutoff)];
    for (const kept of regions) {
      if (slices.due()) await slices.pause();
      if (!kept?.length) continue;
      if (!coverage.blend) visible.push({ vertices: kept, opacity: 1 });
      else for (const band of blendedCoverage(kept, at, bands)) {
        if (slices.due()) await slices.pause();
        visible.push(band);
      }
    }
  }
  return visible;
}

/** 🎭️ Reuses camera-independent coverage for the same baked model and sampled material state. */
export async function surfaceCoverage(model: DrawingModel, primitives: readonly Primitive[], slices: Slices): Promise<DrawingModel> {
  slices.signal?.throwIfAborted();
  let inputs = readCoverageInputs(primitives);
  for (;;) {
    slices.signal?.throwIfAborted();
    if (!inputs.state.length) {
      COVERED.delete(model);
      return model;
    }
    const cached = COVERED.get(model);
    if (cached && sameState(cached.state, inputs.state)) return cached.model;
    const covered = await bakeCoverage(model, inputs.appearances, slices);
    slices.signal?.throwIfAborted();
    const latest = readCoverageInputs(primitives);
    if (sameState(inputs.state, latest.state)) {
      COVERED.set(model, { state: inputs.state, model: covered });
      return covered;
    }
    inputs = latest;
  }
}

async function bakeCoverage(model: DrawingModel, appearances: CoverageInputs["appearances"], slices: Slices): Promise<DrawingModel> {
  const positions = new Floats(), normals = new Floats(), slots = new Ints(), materials = new Ints();
  const tints: DrawingModel["tints"] = [], opacities: number[] = [], bodies: Body[] = [], crossed: number[] = [];
  let textureMaskApproximation: true | undefined;
  const markApproximation = () => { textureMaskApproximation = true; };
  const appearanceOf = (face: number) => appearances[model.slots[face]!]![model.materials[face]!];
  const pushFace = (face: number, points: ArrayLike<number>, opacity: number) => {
    const id = slots.push(model.slots[face]!);
    materials.push(model.materials[face]!);
    const pointAt = positions.extend(9), normalAt = normals.extend(3);
    positions.data.set(points, pointAt);
    normals.data.set(model.normals.subarray(face * 3, face * 3 + 3), normalAt);
    tints.push(model.tints[face]);
    opacities.push(opacity);
    if (model.section) crossed.push(model.section.crossed[face]!);
    return id;
  };
  for (const body of model.bodies) {
    if (!body.faces.some(face => !!appearanceOf(face))) {
      const faces = new Int32Array(body.faces.length);
      for (const [index, face] of body.faces.entries()) {
        if (slices.due()) await slices.pause();
        faces[index] = pushFace(face, model.corners.subarray(face * 9, face * 9 + 9), -1);
      }
      bodies.push({ topology: body.topology, faces });
      continue;
    }
    const builder = new MeshTopologyBuilder(), faces: number[] = [];
    for (const face of body.faces) {
      if (slices.due()) await slices.pause();
      const appearance = appearanceOf(face);
      const fragments = appearance ? await coverFace(model, face, appearance, slices, markApproximation) : undefined;
      const basis = fragments && model.textureBasis;
      const originalFace = basis?.sources?.[face] ?? face;
      const original = basis?.corners ?? model.corners;
      const push = (triangle: Triangle, opacity: number) => {
        const points = triangle.map(weights => corners.map(axis => interpolate(weights, original, originalFace * 9, axis))) as unknown as Triangle;
        const vertices = points.map(point => builder.vertex(...point));
        if (vertices[0] === vertices[1] || vertices[1] === vertices[2] || vertices[2] === vertices[0]) return;
        builder.face(vertices[0]!, vertices[1]!, vertices[2]!);
        faces.push(pushFace(face, [...points[0], ...points[1], ...points[2]], opacity));
      };
      if (!fragments) push(UNIT, -1);
      else for (const fragment of fragments) {
        const { vertices, opacity } = fragment;
        for (let index = 1; index + 1 < vertices.length; index++) {
          if (slices.due()) await slices.pause();
          push([vertices[0]!, vertices[index]!, vertices[index + 1]!], appearance!.blend ? opacity : -1);
        }
      }
    }
    if (!faces.length) continue;
    let topology = builder.step(1024);
    while (!topology) {
      await slices.tick();
      topology = builder.step(1024);
    }
    bodies.push({ topology, faces: Int32Array.from(faces) });
  }
  return {
    count: slots.length, corners: positions.data.subarray(0, positions.length), normals: normals.data.subarray(0, normals.length),
    slots: slots.data.subarray(0, slots.length), materials: materials.data.subarray(0, materials.length), tints, bodies, lines: model.lines,
    faceOpacities: opacities, textureMaskApproximation, section: model.section && { ...model.section, crossed: Uint8Array.from(crossed) },
  };
}

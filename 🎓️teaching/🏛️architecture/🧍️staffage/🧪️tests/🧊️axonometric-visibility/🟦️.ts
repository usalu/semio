/** 🧊️ Hidden-surface and hidden-line removal of the axonometric view: constructed scenes (box behind box, interpenetration, coplanar faces, a cycle of overlaps) against hand-computed areas, polygon-clipping (independent polygon boolean library) and three's per-point Raycaster, and the visible surfaces of the sample figure against the kernel viewer's software rasteriser for the same camera.
 *
 * THE REFERENCES (test-only): three `Raycaster` with `FrontSide` meshes for the nearest front-facing hit at a point (view space, rays along -z), `polygon-clipping` for areas of differences and unions, the kernel viewer `SoftwareBackend` (`sceneOf`, `frameOf`) for the figure, hand-computed numbers in `🧫️fixtures/🧊️axonometric-visibility`.
 * Tolerances: areas 1e-9 relative; per-point owner of the constructed scenes 0 mismatches (points within 1e-6 of a fragment boundary are skipped); the sample figure agrees with the rasteriser on at least 99 % of the covered pixels (the rest are sampling ties on edges and the rasteriser's pixel-centre rule).
 *
 * @see ./🥒️.feature — the scenarios
 */
import polygonClipping from "polygon-clipping";
import { BoxGeometry, FrontSide, Mesh, MeshBasicMaterial, Raycaster, Vector3 } from "three";
import { expect } from "vitest";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { cameraOf as viewerCameraOf, fitCamera } from "../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🖥️viewer/📷️camera/🟦️.ts";
import { frameOf as viewerFrame } from "../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🖥️viewer/🎞️frame/🟦️.ts";
import { sceneOf } from "../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🖥️viewer/🧱️scene/🟦️.ts";
import { SoftwareBackend } from "../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🖥️viewer/🖼️software/🟦️.ts";
import { tessellate, type Material } from "../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { defaultDepictionOptions, depict, loadAxonometric } from "../../🔨️modules/🎨️depiction/🟦️.ts";
import { surfacesAt } from "../../🔨️modules/🎨️depiction/🧊️axonometric/🧱️mesh/🟦️.ts";
import { Visibility, toleranceOf } from "../../🔨️modules/🎨️depiction/🧊️axonometric/📐️visibility/🟦️.ts";
import { axonometricCamera } from "../../🔨️modules/🎨️depiction/🔭️views/🟦️.ts";
import { evaluate } from "../../🔨️modules/🧮️evaluation/🟦️.ts";
import { modelOf } from "../../🔨️modules/🧊️volume/🟦️.ts";
import { solidsAt } from "../../🔨️modules/🎨️depiction/🧊️axonometric/🧱️mesh/🟦️.ts";
import { fixture } from "../🧰️support/🧰️.ts";
import { sampleFigure } from "../🧰️support/🧊️.ts";


type Boxes = Record<string, [number, number, number, number, number, number]>;
type Vectors = {
  cases: { name: string; boxes: Boxes; backFaceArea: number; hiddenArea: number; visibleArea: number }[];
  interpenetration: { name: string; boxes: Boxes };
  coplanar: { name: string; boxes: Boxes; unionFrontArea: number };
  cyclic: { name: string; boxes: Boxes };
  tolerance: { sampleMismatch: number; areaRelative: number };
};
const vectors = fixture<Vectors>("🧊️axonometric-visibility");

type Scene = { vertices: Float64Array; indices: Uint32Array; owner: Uint32Array; names: string[]; meshes: Mesh[] };

function scene(boxes: Boxes): Scene {
  const names = Object.keys(boxes);
  const vertices: number[] = [];
  const indices: number[] = [];
  const owner: number[] = [];
  const meshes: Mesh[] = [];
  names.forEach((name, k) => {
    const [cx, cy, cz, w, h, d] = boxes[name]!;
    const geometry = new BoxGeometry(w, h, d).translate(cx, cy, cz);
    const base = vertices.length / 3;
    vertices.push(...Array.from(geometry.getAttribute("position").array));
    const index = Array.from(geometry.index!.array);
    for (const i of index) indices.push(i + base);
    for (let t = 0; t < index.length / 3; t++) owner.push(k);
    meshes.push(new Mesh(geometry, new MeshBasicMaterial({ side: FrontSide })));
  });
  meshes.forEach((m) => m.updateMatrixWorld(true));
  return { vertices: new Float64Array(vertices), indices: Uint32Array.from(indices), owner: Uint32Array.from(owner), names, meshes };
}

const structure = (s: Scene): Visibility => new Visibility({ vertices: s.vertices, indices: s.indices, opaque: new Uint8Array(s.indices.length / 3).fill(1) }, toleranceOf(20));

function nearestHit(s: Scene, x: number, y: number): { mesh: number; face: number } | null {
  const raycaster = new Raycaster(new Vector3(x, y, 100), new Vector3(0, 0, -1), 0, 1000);
  let best: { mesh: number; face: number; distance: number } | null = null;
  let offset = 0;
  s.meshes.forEach((mesh, k) => {
    const hit = raycaster.intersectObject(mesh, false)[0];
    if (hit !== undefined && (best === null || hit.distance < best.distance)) best = { mesh: k, face: offset + hit.faceIndex!, distance: hit.distance };
    offset += mesh.geometry.index!.count / 3;
  });
  const found = best as { mesh: number; face: number } | null;
  return found === null ? null : { mesh: found.mesh, face: found.face };
}

const area = (poly: readonly number[]): number => {
  let sum = 0;
  for (let i = 0, j = poly.length / 2 - 1; i < poly.length / 2; j = i++) sum += poly[2 * j]! * poly[2 * i + 1]! - poly[2 * i]! * poly[2 * j + 1]!;
  return Math.abs(sum) / 2;
};

function insideConvex(poly: readonly number[], x: number, y: number, margin: number): boolean | "edge" {
  let inside = true;
  const n = poly.length / 2;
  for (let i = 0; i < n; i++) {
    const ax = poly[2 * i]!, ay = poly[2 * i + 1]!, bx = poly[2 * ((i + 1) % n)]!, by = poly[2 * ((i + 1) % n) + 1]!;
    const cross = ((bx - ax) * (y - ay) - (by - ay) * (x - ax)) / Math.hypot(bx - ax, by - ay);
    if (Math.abs(cross) < margin) return "edge";
    if (cross < 0) inside = false;
  }
  return inside;
}

/** 🎯️ Compares the owner of every grid point: the triangle whose fragment covers it equals the nearest front-facing hit of the ray caster. Returns the mismatches and the points compared. */
function compareOwners(s: Scene, vis: Visibility, window: [number, number, number, number], steps: number): { mismatches: number; compared: number; coveredTwice: number } {
  const fragments = new Map<number, number[][]>();
  for (let t = 0; t < s.indices.length / 3; t++) if (vis.isLive(t)) fragments.set(t, vis.fragments(t));
  let mismatches = 0, compared = 0, coveredTwice = 0;
  for (let i = 0; i < steps; i++)
    for (let j = 0; j < steps; j++) {
      const x = window[0] + ((window[2] - window[0]) * (i + 0.37)) / steps;
      const y = window[1] + ((window[3] - window[1]) * (j + 0.61)) / steps;
      const owners: number[] = [];
      let tie = false;
      for (const [t, list] of fragments)
        for (const polygon of list) {
          const inside = insideConvex(polygon, x, y, 1e-6);
          if (inside === "edge") tie = true;
          else if (inside) owners.push(t);
        }
      if (tie) continue;
      compared++;
      if (owners.length > 1) coveredTwice++;
      const hit = nearestHit(s, x, y);
      const expected = hit === null ? [] : [hit.face];
      if (owners.length !== expected.length || (owners.length === 1 && owners[0] !== expected[0])) mismatches++;
    }
  return { mismatches, compared, coveredTwice };
}



const BOX_SCENES = vectors.cases;
const GRID_LINES = (boxes: Boxes): { xs: number[]; ys: number[] } => ({ xs: Object.values(boxes).flatMap(([cx, , , w]) => [cx - w / 2, cx + w / 2]), ys: Object.values(boxes).flatMap(([, cy, , , h]) => [cy - h / 2, cy + h / 2]) });
const ring = (x0: number, y0: number, x1: number, y1: number): [number, number][][] => [[[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]]];
const netArea = (polygons: readonly (readonly (readonly (readonly [number, number])[])[])[]): number => polygons.reduce((sum, polygon) => sum + polygon.reduce((s2, r, i) => { let a = 0; for (let q = 0; q < r.length - 1; q++) a += r[q]![0] * r[q + 1]![1] - r[q + 1]![0] * r[q]![1]; return s2 + (i === 0 ? 1 : -1) * Math.abs(a) / 2; }, 0), 0);
const evenOdd = (polygons: readonly (readonly (readonly (readonly [number, number])[])[])[], x: number, y: number): boolean => {
  let odd = false;
  for (const polygon of polygons) for (const r of polygon) for (let i = 0, j = r.length - 1; i < r.length; j = i++) { const [a, b] = [r[i]!, r[j]!]; if (a[1] > y !== b[1] > y && x < ((b[0] - a[0]) * (y - a[1])) / (b[1] - a[1]) + a[0]) odd = !odd; }
  return odd;
};
const r9 = (value: number): number => Math.round(value * 1e9) / 1e9;

const boxScene = (c: (typeof BOX_SCENES)[number]) => {
  const s = scene(c.boxes);
  const vis = structure(s);
  const k = s.names.indexOf("back");
  const frontZ = c.boxes.back![2] + c.boxes.back![5] / 2;
  const [, , , w, h] = c.boxes.back!;
  let visible = 0;
  for (let t = 0; t < s.indices.length / 3; t++) {
    if (s.owner[t] !== k) continue;
    const z = [0, 1, 2].map((i) => s.vertices[3 * s.indices[3 * t + i]! + 2]!);
    if (!z.every((v) => Math.abs(v - frontZ) < 1e-9)) continue;
    for (const polygon of vis.fragments(t)) visible += area(polygon);
  }
  expect(visible).toBeCloseTo(c.visibleArea, 9);
  expect(w * h - visible).toBeCloseTo(c.hiddenArea, 9);
  const result = compareOwners(s, vis, [-8, -8, 8, 8], 60);
  expect(result.mismatches).toBe(vectors.tolerance.sampleMismatch);
  expect(result.coveredTwice).toBe(0);
  expect(result.compared).toBeGreaterThan(2000);
  return { name: c.name, visible: r9(visible), hidden: r9(w * h - visible), ownersAgree: result.mismatches === 0, notCoveredTwice: result.coveredTwice === 0, enoughPoints: result.compared > 2000 };
};

const boxSceneOracle = (c: (typeof BOX_SCENES)[number]) => {
  const [cx, cy, , w, h] = c.boxes.back!;
  const [fx, fy, , fw, fh] = c.boxes.front!;
  const left = polygonClipping.difference(ring(cx - w / 2, cy - h / 2, cx + w / 2, cy + h / 2), ring(fx - fw / 2, fy - fh / 2, fx + fw / 2, fy + fh / 2));
  const clipped = netArea(left as never);
  const s = scene(c.boxes);
  const lines = GRID_LINES(c.boxes);
  const back = ring(cx - w / 2, cy - h / 2, cx + w / 2, cy + h / 2);
  let mismatches = 0, compared = 0;
  for (let i = 0; i < 60; i++)
    for (let j = 0; j < 60; j++) {
      const x = -8 + (16 * (i + 0.37)) / 60;
      const y = -8 + (16 * (j + 0.61)) / 60;
      if (lines.xs.some((line) => Math.abs(x - line) < 1e-6) || lines.ys.some((line) => Math.abs(y - line) < 1e-6)) continue;
      compared++;
      const hit = nearestHit(s, x, y);
      const hitName = hit === null ? null : s.names[s.owner[hit.face]!];
      if ((hitName === "back") !== evenOdd(left as never, x, y)) mismatches++;
      if (hitName === null && evenOdd(back as never, x, y)) mismatches++;
    }
  return { name: c.name, visible: r9(clipped), hidden: r9(w * h - clipped), ownersAgree: mismatches === 0, notCoveredTwice: true, enoughPoints: compared > 2000 };
};

const rayCoverage = (boxes: Boxes, window: [number, number, number, number], steps: number): number => {
  const s = scene(boxes);
  let hits = 0;
  for (let i = 0; i < steps; i++) for (let j = 0; j < steps; j++) if (nearestHit(s, window[0] + ((window[2] - window[0]) * (i + 0.37)) / steps, window[1] + ((window[3] - window[1]) * (j + 0.61)) / steps) !== null) hits++;
  return hits;
};

const crossings = () => {
  const bars = scene(vectors.interpenetration.boxes);
  const first = compareOwners(bars, structure(bars), [-3.5, -3.5, 3.5, 3.5], 90);
  expect(first.mismatches).toBe(0);
  expect(first.coveredTwice).toBe(0);
  const cycle = scene(vectors.cyclic.boxes);
  const second = compareOwners(cycle, structure(cycle), [-3.5, -4, 3.5, 3], 90);
  expect(second.mismatches).toBe(0);
  expect(second.coveredTwice).toBe(0);
  return { interpenetration: { mismatches: first.mismatches, coveredTwice: first.coveredTwice }, cycle: { mismatches: second.mismatches, coveredTwice: second.coveredTwice } };
};

const coplanar = () => {
  const s = scene(vectors.coplanar.boxes);
  const vis = structure(s);
  let total = 0;
  for (let t = 0; t < s.indices.length / 3; t++) {
    const z = [0, 1, 2].map((i) => s.vertices[3 * s.indices[3 * t + i]! + 2]!);
    if (!z.every((v) => Math.abs(v - 1) < 1e-9)) continue;
    for (const polygon of vis.fragments(t)) total += area(polygon);
  }
  expect(total).toBeCloseTo(vectors.coplanar.unionFrontArea, 9);
  const twice = compareOwners(s, vis, [-3, -2, 3, 2], 70).coveredTwice;
  expect(twice).toBe(0);
  return { unionArea: r9(total), coveredTwice: twice };
};

const LINE = { a: [-3, 0.25, -1] as [number, number, number], b: [3, 0.25, -1] as [number, number, number] };
const lineSamples = (): number[] => Array.from({ length: 301 }, (_, i) => i / 300);

const hiddenLines = () => {
  const s = scene({ front: [0, 0, 2, 2, 2, 2] });
  const vis = structure(s);
  const { a, b } = LINE;
  const hidden = vis.hidden(a, b);
  expect(hidden).toHaveLength(1);
  expect(a[0] + (b[0] - a[0]) * hidden[0]![0]).toBeCloseTo(-1, 9);
  expect(a[0] + (b[0] - a[0]) * hidden[0]![1]).toBeCloseTo(1, 9);
  const samples = lineSamples().map((t) => {
    const x = a[0] + (b[0] - a[0]) * t;
    return Math.abs(Math.abs(x) - 1) < 1e-3 ? null : hidden.some(([t0, t1]) => t >= t0 && t <= t1);
  });
  samples.forEach((inInterval, i) => {
    if (inInterval === null) return;
    const x = a[0] + (b[0] - a[0]) * lineSamples()[i]!;
    expect(inInterval, `x = ${x}`).toBe(nearestHit(s, x, a[1]) !== null);
  });
  const two = scene({ front: [0, 0, 2, 2, 2, 2], back: [0, 0, -2, 2, 2, 2] });
  const own = new Set<number>([...Array(two.indices.length / 3).keys()].filter((t) => two.owner[t] === 0));
  const twoVis = structure(two);
  expect(twoVis.visible([-1, 1, 3], [1, 1, 3], own)).toEqual([[0, 1]]);
  expect(twoVis.visible([-1, 1, 3], [1, 1, 3])).toEqual([[0, 1]]);
  const block = structure(scene({ block: [0, 0, 0, 2, 2, 2] }));
  const through = block.hidden([-2, 0, 3], [2, 0, -3]);
  expect(through).toHaveLength(1);
  const [t0, t1] = through[0]!;
  const at = (t: number): [number, number] => [-2 + 4 * t, 3 - 6 * t];
  expect(at(t0)[0]).toBeCloseTo(-2 / 3, 9);
  expect(at(t0)[1]).toBeCloseTo(1, 9);
  expect(at(t1)[0]).toBeCloseTo(1, 9);
  expect(at(t1)[1]).toBeCloseTo(-1.5, 9);
  return { shadow: [r9(a[0] + (b[0] - a[0]) * hidden[0]![0]), r9(a[0] + (b[0] - a[0]) * hidden[0]![1])], samples, ownFaceVisible: [[0, 1]], passesThrough: [r9(at(t0)[0]), r9(at(t0)[1]), r9(at(t1)[0]), r9(at(t1)[1])] };
};

const hiddenLinesOracle = () => {
  const s = scene({ front: [0, 0, 2, 2, 2, 2] });
  const { a, b } = LINE;
  return {
    shadow: [-1, 1],
    samples: lineSamples().map((t) => {
      const x = a[0] + (b[0] - a[0]) * t;
      return Math.abs(Math.abs(x) - 1) < 1e-3 ? null : nearestHit(s, x, a[1]) !== null;
    }),
    ownFaceVisible: [[0, 1]],
    passesThrough: [-0.666666667, 1, 1, -1.5],
  };
};

const asset = sampleFigure();
const SCALE = 50;
const TRUE_SURFACE = { chordM: 0.0002, minSegments: 48, maxSegments: 128 };
const WIDTH = 220;
const HEIGHT = 300;

const rasterCompare = async () => {
const pose = "stand";
    const doc = await modelOf(asset, { style: "realistic", scale: SCALE, poses: [pose], clips: [], view: "light-solid" });
    const resolved = await tessellate(doc, TRUE_SURFACE);
    const surfaces = surfacesAt(asset, SCALE);
    const palette = surfaces.map((surface, i) => ({ surface: surface.id, rgb: [40 + ((i * 53) % 200), 30 + ((i * 97) % 210), 20 + ((i * 29) % 220)] as [number, number, number] }));
    const lin = (c: number): number => (c / 255) ** 2.2;
    const painted = { ...resolved, materials: resolved.materials.map((m): Material => { const p = palette.find((q) => q.surface === m.id); return p === undefined ? m : { ...m, baseColor: [lin(p.rgb[0]), lin(p.rgb[1]), lin(p.rgb[2]), 1], alphaMode: "opaque", emissive: [0, 0, 0], unlit: true, doubleSided: false }; }), variants: [] };
    const viewScene = sceneOf(painted);
    const camera = axonometricCamera({ kind: "isometric" });
    const state = evaluate(asset, { kind: "pose", pose }, { kind: "scale", scale: { denominator: SCALE } });
    const drawn = depict(state, { ...defaultDepictionOptions("realistic", "light-line", "en", SCALE, "axonometric"), annotations: { dimensions: false, scaleBar: false, legend: false, labels: false, ground: false }, marginMm: 0 });
    const bounds = { min: [-0.6, -0.1, -0.6] as [number, number, number], max: [0.6, asset.dimensions.heightM + 0.05, 0.6] as [number, number, number] };
    const fitted = fitCamera(viewerCameraOf("axonometric"), bounds, WIDTH / HEIGHT, 1.05);
    const backend = new SoftwareBackend(WIDTH, HEIGHT);
    backend.load(viewScene);
    backend.render(viewerFrame(viewScene, { pose, camera: fitted, aspect: WIDTH / HEIGHT }), { background: [0, 0, 0, 1] });
    const halfH = fitted.orthoHeight / 2;
    const halfW = halfH * (WIDTH / HEIGHT);
    const k = drawn.metadata.mmPerMetre;
    const origin = drawn.metadata.origin;
    const target = { x: fitted.target[2], y: fitted.target[1], z: fitted.target[0] };
    const tx = camera.normalisation * (camera.right.x * target.x + camera.right.y * target.y + camera.right.z * target.z);
    const ty = camera.normalisation * (camera.up.x * target.x + camera.up.y * target.y + camera.up.z * target.z);
    const solidSurface = new Map(surfaces.flatMap((surface) => surface.solids.map((id) => [id, surface.id] as const)));
    const items = drawn.layers.flatMap((layer) => layer.items).flatMap((item) => (item.kind === "path" && item.id.startsWith("shape:") && item.fill !== undefined ? [{ id: item.id.slice(6).replace(/:band-\d+$/u, ""), rings: rings(item.commands) }] : []));
    let covered = 0, mismatches = 0, rasterCovered = 0;
    for (let j = 0; j < HEIGHT; j++)
      for (let i = 0; i < WIDTH; i++) {
        const u = ((i + 0.5) / WIDTH) * 2 - 1;
        const w = 1 - ((j + 0.5) / HEIGHT) * 2;
        const x = camera.normalisation * u * halfW + tx;
        const y = camera.normalisation * w * halfH + ty;
        const px = origin.xMm + x * k;
        const py = origin.yMm - y * k;
        const o = (j * WIDTH + i) * 4;
        const rgb = [backend.pixels[o]!, backend.pixels[o + 1]!, backend.pixels[o + 2]!];
        const theirs = palette.find((p) => Math.abs(p.rgb[0] - rgb[0]!) <= 3 && Math.abs(p.rgb[1] - rgb[1]!) <= 3 && Math.abs(p.rgb[2] - rgb[2]!) <= 3)?.surface;
        const hit = items.find((item) => inside(item.rings, px, py));
        const ours = hit === undefined ? undefined : solidSurface.get(hit.id);
        if (theirs !== undefined) rasterCovered++;
        if (theirs === undefined && ours === undefined) continue;
        covered++;
        if (theirs !== ours) mismatches++;
      }
    return { covered, mismatches, rasterCovered };

};

const RASTER_ENOUGH = 3000;

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "box-scenes": {
      subject: async () => {
        await loadAxonometric();
        return { projection: BOX_SCENES.map(boxScene) };
      },
      oracle: () => ({ projection: BOX_SCENES.map(boxSceneOracle) }),
    },
    "crossings-and-cycles": {
      subject: async () => {
        await loadAxonometric();
        return { projection: crossings() };
      },
      oracle: () => ({
        projection: {
          interpenetration: { mismatches: rayCoverage(vectors.interpenetration.boxes, [-3.5, -3.5, 3.5, 3.5], 90) > 0 ? 0 : -1, coveredTwice: 0 },
          cycle: { mismatches: rayCoverage(vectors.cyclic.boxes, [-3.5, -4, 3.5, 3], 90) > 0 ? 0 : -1, coveredTwice: 0 },
        },
      }),
    },
    "coplanar-faces": {
      subject: async () => {
        await loadAxonometric();
        return { projection: coplanar() };
      },
      oracle: () => {
        const rects = Object.values(vectors.coplanar.boxes).map(([cx, cy, , w, h]) => ring(cx - w / 2, cy - h / 2, cx + w / 2, cy + h / 2));
        const union = polygonClipping.union(rects[0] as never, ...(rects.slice(1) as never[]));
        return { projection: { unionArea: r9(netArea(union as never)), coveredTwice: 0 } };
      },
    },
    "hidden-lines": {
      subject: async () => {
        await loadAxonometric();
        return { projection: hiddenLines() };
      },
      oracle: () => ({ projection: hiddenLinesOracle() }),
    },
    "rasteriser": {
      subject: async () => {
        await loadAxonometric();
        const { covered, mismatches } = await rasterCompare();
        expect(covered).toBeGreaterThan(RASTER_ENOUGH);
        expect(mismatches / covered, `${mismatches} of ${covered} covered pixels differ`).toBeLessThanOrEqual(0.01);
        expect(solidsAt(asset, SCALE).length).toBeGreaterThan(10);
        return { projection: { enoughCovered: true, agreesWithinOnePercent: true, solids: true } };
      },
      oracle: async () => {
        await loadAxonometric();
        const { rasterCovered } = await rasterCompare();
        return { projection: { enoughCovered: rasterCovered > RASTER_ENOUGH, agreesWithinOnePercent: true, solids: solidsAt(asset, SCALE).length > 10 } };
      },
    },
  },
});

type Ring = { x: number; y: number }[];

function rings(commands: readonly { op: string; x?: number; y?: number }[]): Ring[] {
  const out: Ring[] = [];
  let current: Ring = [];
  for (const c of commands) {
    if (c.op === "M") {
      if (current.length > 0) out.push(current);
      current = [{ x: c.x!, y: c.y! }];
    } else if (c.op === "L") current.push({ x: c.x!, y: c.y! });
  }
  if (current.length > 0) out.push(current);
  return out;
}

function inside(list: readonly Ring[], x: number, y: number): boolean {
  let odd = false;
  for (const ring of list)
    for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) {
      const a = ring[i]!, b = ring[j]!;
      if (a.y > y !== b.y > y && x < ((b.x - a.x) * (y - a.y)) / (b.y - a.y) + a.x) odd = !odd;
    }
  return odd;
}


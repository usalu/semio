/** 📏️ JS-side cost of the React terrain layer at 129×129: `node_modules/.bin/esbuild --bundle --platform=node --format=esm "<this file>" --outfile=<scratch>/bench.mjs && node <scratch>/bench.mjs`.
 * The mesh payload is synthetic (the seven arrays of the real size and value shape); the wasm kernel's own time is not included. */
import { performance } from "node:perf_hooks";
import { BufferAttribute, BufferGeometry, PerspectiveCamera, Sprite, Group } from "three";
import * as element from "../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗺️WorldTerrainLayer/🟦️.tsx";
import { TerrainTileRenderer } from "../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗺️WorldTerrainLayer/🧵️tile-stream/🟦️.ts";
import * as shading from "../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗺️WorldTerrainLayer/🎨️shading/🟦️.ts";
import { parseTerrainOverlayDescriptor } from "../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗺️WorldTerrainLayer/🗺️overlays/🟦️.tsx";
import { terrainBrushOutline, terrainBrushOutlineLift } from "../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗺️WorldTerrainLayer/🖌️brush/⭕️outline.ts";

const N = 129;
(globalThis as { document?: unknown }).document = { createElement: () => ({ width: 0, height: 0, getContext: () => ({ set fillStyle(_: unknown) {}, fillRect() {}, createLinearGradient: () => ({ addColorStop() {} }), createImageData: (w: number, h: number) => ({ data: new Uint8ClampedArray(w * h * 4) }), putImageData() {} }) }) };

const rows = (bump: number) => Array.from({ length: N }, (_, r) => Array.from({ length: N }, (_, c) => Math.round(1000 * (500 + 80 * Math.sin(r / 9) * Math.cos(c / 7) + (r === 64 && c === 64 ? bump : 0)))));
const terrainJson = (bump: number, extra: object = {}) => JSON.stringify({
  elevationGrid: { bounds: [8, 47, 8.02, 47.02], rowsMillimetres: rows(bump) }, projectOriginLon: 8.01, projectOriginLat: 47.01, exaggeration: 2, ...extra,
  overlays: { positions: Array.from({ length: 20 }, (_, i) => ({ id: `p${i}`, name: `Position ${i}`, coordinates: [8.01, 47.01] })), routes: [], regions: [] },
});
function mesh(): string {
  const m = { positions: [] as number[], normals: [] as number[], indices: [] as number[], uvs: [] as number[], slopeUvs: [] as number[], aspectUvs: [] as number[], hillshadeUvs: [] as number[] };
  const f = Math.fround;
  for (let r = 0; r < N; r++) for (let c = 0; c < N; c++) {
    const h = 500 + 80 * Math.sin(r / 9) * Math.cos(c / 7);
    m.positions.push(f((c - 64) * 11.84), f((64 - r) * 17.37), f(h * 2));
    const x = -0.7 * Math.sin(r / 9) * Math.sin(c / 7), y = 0.4 * Math.cos(r / 9) * Math.cos(c / 7), l = Math.hypot(x, y, 1);
    m.normals.push(f(x / l), f(y / l), f(1 / l));
    for (const uvs of [m.uvs, m.slopeUvs, m.aspectUvs, m.hillshadeUvs]) uvs.push(0.5, f((h - 420) / 160));
    if (r < N - 1 && c < N - 1) { const a = r * N + c; m.indices.push(a, a + N, a + 1, a + 1, a + N, a + N + 1); }
  }
  return JSON.stringify(m);
}
const meshJson = mesh();
const session = () => ({
  free() {}, set_project_origin() {}, set_exaggeration() {}, set_sun() {}, set_elevation_grid_json: (json: string) => !!JSON.parse(json), pickElevationGridJson: () => "null",
  visible_terrain_tiles_json: () => '[{"z":0,"x":0,"y":0,"key":"0/0/0"}]', upload_elevation_tile: () => true, evict_terrain_tile() {}, terrain_tile_mesh_json: () => meshJson, terrain_overlay_tile_json: () => "null", terrain_origin_elevation: () => 0,
});
type Payload = shading.TerrainTileRampPayload & { positions: number[]; normals: number[]; indices: number[] };
const geometry = (m: Payload) => {
  const g = new BufferGeometry();
  g.setAttribute("position", new BufferAttribute(new Float32Array(m.positions), 3));
  g.setAttribute("normal", new BufferAttribute(new Float32Array(m.normals), 3));
  shading.attachTerrainRamps(g, m);
  g.setIndex(m.indices);
  return g;
};
const time = async (label: string, run: () => unknown, times = 15) => {
  const samples: number[] = [];
  for (let i = 0; i < times; i++) { const start = performance.now(); await run(); samples.push(performance.now() - start); }
  samples.sort((a, b) => a - b);
  console.log(`${label.padEnd(58)} ${samples[times >> 1]!.toFixed(3)} ms`);
};

const sessions = { count: 0 };
const make = (json: string, changed: (map: Map<string, BufferGeometry>) => void) => {
  const style = element.parseWorldTerrainStyle(json)!;
  return new TerrainTileRenderer<BufferGeometry, Payload>(style, changed, {
    createSession: async () => (sessions.count++, session()), geometry, publish: () => {},
    ...("relightTerrainRamp" in shading ? { shade: (shading as unknown as { relightTerrainRamp: never }).relightTerrainRamp } : {}),
  });
};
const parse = (json: string) => (element.parseWorldTerrainStyle(json), JSON.stringify(parseTerrainOverlayDescriptor(json).overlays));
const a = terrainJson(0), b = terrainJson(5);
console.log(`mesh payload ${meshJson.length} bytes, scene terrain JSON ${a.length} bytes`);
await time("scene JSON: style + overlay descriptor parse", () => parse(a));
await time("mesh JSON.parse", () => JSON.parse(meshJson));
const payload = JSON.parse(meshJson) as Payload;
await time("mesh arrays -> BufferGeometry", () => geometry(payload));

let latest = new Map<string, BufferGeometry>();
const changed = (map: Map<string, BufferGeometry>) => void (latest = map);
let renderer = make(a, changed);
renderer.scheduleRefresh("camera");
await renderer.init();
let flip = 0;
let blanked = 0;
sessions.count = 0;
await time("stroke: scene JSON to new geometry", async () => {
  const json = flip++ % 2 ? a : b;
  parse(json);
  const style = element.parseWorldTerrainStyle(json)!;
  if ("update" in renderer) (renderer as unknown as { update(s: object): void }).update(style);
  else {
    renderer.dispose();
    blanked++;
    renderer = make(json, changed);
    renderer.scheduleRefresh("camera");
    await renderer.init();
  }
  if (!latest.size) throw new Error("no geometry");
});
console.log(`  15 strokes: new sessions ${sessions.count}, blank terrain ${blanked}`);
await time("sun change: renderer relight", () => renderer.relight({ azimuthDegrees: (flip++ * 7) % 360, altitudeDegrees: 45 }));
await time("display mode aspect: first ramp texture of a ramp", () => shading.createTerrainRampTexture("aspect", "viridis"), 1);
for (const mode of ["elevation", "aspect"] as const) await time(`display mode ${mode}: ramp texture`, () => shading.createTerrainRampTexture(mode, "hypsometric"));
await time("display mode: scene JSON reparse", () => parse(terrainJson(0, { displayMode: "slope" })));
await time("display mode: uv swap", () => shading.showTerrainRamp(latest.get("0/0/0")!, "slope"));

const g = latest.get("0/0/0")!;
await time("pointer move: brush ring (radius 4, new sample)", () => { terrainBrushOutlineLift(g.getAttribute("position").array); terrainBrushOutline(g.getAttribute("position").array, g.getIndex()!.array, [N, N], [64 + (flip++ % 3), 64], 4); });
await time("pointer move: brush ring first use after an edit", () => terrainBrushOutline(g.getAttribute("position").array, g.getIndex()!.array.slice(), [N, N], [64, 64], 4));

for (const labels of [17, 512]) {
  const root = new Group();
  for (let i = 0; i < labels; i++) { const s = new Sprite(); s.userData.contourLabel = {}; root.add(s); }
  const camera = new PerspectiveCamera();
  await time(`per frame: declutter view key, ${labels} labels`, () => {
    const sprites: Sprite[] = [];
    root.traverse((node) => { if (node.userData.contourLabel) sprites.push(node as Sprite); });
    return [800, 600, ...camera.matrixWorld.elements, ...camera.projectionMatrix.elements, ...sprites.map((sprite) => sprite.uuid + sprite.position.toArray().join() + sprite.scale.x)].join();
  }, 101);
}
renderer.dispose();

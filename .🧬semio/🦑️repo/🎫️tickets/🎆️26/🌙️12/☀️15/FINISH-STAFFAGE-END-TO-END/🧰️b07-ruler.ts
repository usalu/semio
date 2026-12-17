/** 📏️ Ruler of batch b07: for each asset the rest frames of the bones and the world box (rest pose and default pose) of every body solid of the realistic volume and of every styled volume at the given scales; for the realistic solids also the convex outline per view at rest. A ruler to draw by: nothing is written to the catalog.
 * Run: `repo capacity run --memory=1500 --cpu=1 -- repo tools exec --light bun -- <this file> --asset a,b [--scales 500,200] --out <dir>` → `<dir>/<slug>.json`
 */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const S = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(pathToFileURL(join(S, path)).href);
const { assetPathsFromFiles, DEFAULT_CATALOG_ROOT, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { worldSolids } = await load("🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts");

const flags = new Map<string, string>();
for (let i = 2; i < process.argv.length; i += 2) flags.set(process.argv[i]!.replace(/^--/u, ""), process.argv[i + 1] ?? "");
const slugs = (flags.get("asset") ?? "").split(",").filter(Boolean);
const scales = (flags.get("scales") ?? "500,200").split(",").map(Number);
const out = resolve(flags.get("out")!);
mkdirSync(out, { recursive: true });
const root = DEFAULT_CATALOG_ROOT;
const entries = await assetPathsFromFiles(root);
const r5 = (n: number): number => Math.round(n * 1e5) / 1e5 + 0;

function hull(points: [number, number][]): [number, number][] {
  const p = [...points].sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  const cross = (o: [number, number], a: [number, number], b: [number, number]): number => (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
  const lower: [number, number][] = [];
  for (const q of p) { while (lower.length >= 2 && cross(lower[lower.length - 2]!, lower[lower.length - 1]!, q) <= 1e-12) lower.pop(); lower.push(q); }
  const upper: [number, number][] = [];
  for (const q of p.reverse()) { while (upper.length >= 2 && cross(upper[upper.length - 2]!, upper[upper.length - 1]!, q) <= 1e-12) upper.pop(); upper.push(q); }
  return [...lower.slice(0, -1), ...upper.slice(0, -1)];
}
/** Thins a convex outline to the corners that turn by more than `deg`. */
function corners(ring: [number, number][], deg: number): [number, number][] {
  const n = ring.length;
  if (n <= 8) return ring;
  return ring.filter((q, i) => {
    const a = ring[(i + n - 1) % n]!, b = ring[(i + 1) % n]!;
    const t = Math.abs(Math.atan2(b[1] - q[1], b[0] - q[0]) - Math.atan2(q[1] - a[1], q[0] - a[0]));
    return Math.min(t, 2 * Math.PI - t) * 180 / Math.PI > deg;
  });
}

for (const slug of slugs) {
  const entry = entries.find((e: any) => e.folder === slug);
  const asset = JSON.parse(readFileSync(entry.path, "utf8")).asset;
  const withRest = (a: any): any => { const c = structuredClone(a); c.poses.push({ ...structuredClone(c.poses[0]), id: "rest-ruler", bones: {}, ground: undefined, contacts: undefined, key: undefined }); return c; };
  const stateOf = (a: any, pose: string, scale: number): any => evaluate(a, { kind: "pose", pose }, a.representations[`${scale}`]?.status === "authored" ? { kind: "scale", scale: { denominator: scale } } : undefined);
  const measure = (a: any, scale: number, wantHull: boolean): any[] => {
    const c = withRest(a);
    const rest = worldSolids(c, stateOf(c, "rest-ruler", scale).bones, scale);
    const posed = worldSolids(c, stateOf(c, c.presentation.defaultPose, scale).bones, scale);
    const boxOf = (w: any): number[] => { const b = [Infinity, Infinity, Infinity, -Infinity, -Infinity, -Infinity]; for (let i = 0; i < w.positions.length; i += 3) for (let k = 0; k < 3; k++) { b[k] = Math.min(b[k]!, w.positions[i + k]); b[k + 3] = Math.max(b[k + 3]!, w.positions[i + k]); } return b.map(r5); };
    return rest.map((w: any, index: number) => {
      const o: any = { id: w.id, bone: w.bone, box: boxOf(w), posed: boxOf(posed[index]) };
      if (wantHull) {
        const pts = (ax: number, ay: number): [number, number][] => { const l: [number, number][] = []; for (let i = 0; i < w.positions.length; i += 3) l.push([w.positions[i + ax], w.positions[i + ay]]); return corners(hull(l), 12).map(([x, y]) => [r5(x), r5(y)] as [number, number]); };
        o.hull = { elevation: pts(0, 1), front: pts(2, 1), plan: pts(0, 2) };
      }
      return o;
    });
  };
  const c0 = withRest(asset);
  const frames = (pose: string): any => Object.fromEntries(Object.entries(stateOf(c0, pose, 50).bones as Record<string, any>).map(([id, b]) => [id, JSON.parse(JSON.stringify(b.frame, (_k, v) => (typeof v === "number" ? r5(v) : v)))]));
  const result: any = { asset: slug, dimensions: asset.dimensions, defaultPose: asset.presentation.defaultPose, frames: frames("rest-ruler"), posedFrames: frames(asset.presentation.defaultPose), real: {}, styles: {} };
  for (const scale of scales) {
    try { result.real[scale] = measure(asset, scale, scale === 500); } catch (error) { result.real[scale] = `failed: ${(error as Error).message}`; }
  }
  for (const id of ["goofy", "aquarell", "manga", "futuristic", "retro"]) {
    const document = await readRendition(entry.categoryFolder, entry.folder, id, root);
    result.styles[id] = {};
    for (const scale of scales) {
      const body = document?.rendition.volumes?.[`${scale}`]?.body;
      if (body === undefined) continue;
      const clone = structuredClone(asset);
      clone.volumes[`${scale}`] = { ...clone.volumes[`${scale}`], status: "authored", denominator: scale, body: body.map(({ swatch: _s, ...solid }: any) => solid), thermal: [], structure: [] };
      try { result.styles[id][scale] = measure(clone, scale, false); } catch (error) { result.styles[id][scale] = `failed: ${(error as Error).message}`; }
    }
  }
  writeFileSync(join(out, `${slug}.json`), JSON.stringify(result));
  console.log(`${slug}: frames ${Object.keys(result.frames).length}, real ${scales.map((s) => (Array.isArray(result.real[s]) ? result.real[s].length : result.real[s])).join("/")}, styles ${Object.entries(result.styles).map(([k, v]: any) => `${k} ${scales.map((s) => (Array.isArray(v[s]) ? v[s].length : v[s] ?? "-")).join("/")}`).join(", ")}`);
}

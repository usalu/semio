/** 🏠️ Silhouette of a house rendition of the style `STYLE`, like with like (the probe of the futuristic lane, `🧰️futuristic/🏠️house-silhouette.ts`, with the style as a variable): per view the edges of the 3D body against the 2D drawing of the same rendition, without and with terrain and water on both sides; the limit is 5 %.
 * STYLE=<style> bun style-silhouette-slope-cantilever-house.ts --asset <slug> --scale <denominator> [--pose <id> | --clip <id> --t <s>] */
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const S = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(join(S, path));
const { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles, loadStyles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { poseSoup, surfacesAt } = await load("🔨️modules/🎨️depiction/🧊️axonometric/🧱️mesh/🟦️.ts");
const { Slots, frameDataOf } = await load("🔨️modules/🧊️volume/🧷️frames/🟦️.ts");
const { solidLook } = await load("🔨️modules/🧊️volume/🎨️looks/🟦️.ts");
const { longestArrowMm } = await load("🔨️modules/🎨️depiction/🏗️structural-view/🟦️.ts");

const flags = new Map<string, string>();
for (let i = 2; i < process.argv.length; i += 2) flags.set(process.argv[i]!.replace(/^--/u, ""), process.argv[i + 1] ?? "");
const slug = flags.get("asset")!, SCALE = Number(flags.get("scale") ?? 50), KEY = String(SCALE), LIMIT = 0.05;
const root = DEFAULT_CATALOG_ROOT;
const loaded = (await loadCatalogFromFiles(root, undefined, new Set([slug]))).loaded.find((l: any) => l.asset.id === slug);
const style = (await loadStyles(root)).map((e: any) => e.style).find((s: any) => s.id === (process.env.STYLE ?? "futuristic"));
const rendition = (await readRendition(loaded.categoryFolder, loaded.folder, (process.env.STYLE ?? "futuristic"), root)).rendition;
const asset = loaded.asset, clone = structuredClone(asset);
clone.representations[KEY].geometry = rendition.representations[KEY].geometry;
clone.volumes[KEY] = { ...clone.volumes[KEY], body: rendition.volumes[KEY].body.map(({ swatch: _s, ...solid }: any) => solid), thermal: [], structure: [] };
const query = flags.has("clip") ? { kind: "clip", clip: flags.get("clip")!, timeS: Number(flags.get("t") ?? 0) } : { kind: "pose", pose: flags.get("pose") ?? asset.presentation.defaultPose };
const selector = { kind: "scale", scale: { denominator: SCALE } } as const;
const state = evaluate(clone, query, selector), drawn = evaluate(asset, query, selector, { style, rendition });
const slots = new Slots(), mm = SCALE / 1000;
const frame = frameDataOf({ asset: clone, views: ["light-solid"], theme: "light", mm, longestMm: longestArrowMm(clone.dimensions.heightM / mm), looks: { thermal: undefined, forces: undefined, moments: undefined, fixed: { "light-solid": solidLook("light", "light-solid", surfacesAt(clone, SCALE, "body")) } }, slots }, state, {});
const soup = poseSoup(clone, frame, slots.map, SCALE, "body");
const ground = new Set<string>(rendition.volumes[KEY].body.filter((s: any) => s.role === "ground").map((s: any) => s.id));
const isGround = (id: string): boolean => ground.has(id) || ground.has(id.replace(/-\d+$/u, ""));
const AXES = { elevation: [0, 1], front: [2, 1], plan: [0, 2] } as const;
let worst = 0;
for (const [view, [px, py]] of Object.entries(AXES)) {
  const cells: string[] = [];
  for (const withGround of [false, true]) {
    const a = [Infinity, Infinity, -Infinity, -Infinity], b = [Infinity, Infinity, -Infinity, -Infinity];
    const grow = (box: number[], x: number, y: number): void => { box[0] = Math.min(box[0]!, x); box[1] = Math.min(box[1]!, y); box[2] = Math.max(box[2]!, x); box[3] = Math.max(box[3]!, y); };
    for (let t = 0; t < soup.part.length; t++) {
      const p = soup.parts[soup.part[t]!]!;
      if (p.kind !== "solid" || (!withGround && (p.role === "ground" || isGround(p.id)))) continue;
      for (let c = 0; c < 3; c++) { const i = soup.indices[3 * t + c]!, v = [soup.vertices[3 * i + 2]!, soup.vertices[3 * i + 1]!, soup.vertices[3 * i]!]; grow(a, v[px]!, v[py]!); }
    }
    for (const e of drawn.shapes[view] as any[]) if (withGround || !isGround(e.shape.id)) for (const ring of e.rings) for (const q of ring) grow(b, q.x, q.y);
    const w = b[2]! - b[0]!, h = b[3]! - b[1]!;
    const d = Math.max(Math.abs(a[0]! - b[0]!) / w, Math.abs(a[2]! - b[2]!) / w, Math.abs(a[1]! - b[1]!) / h, Math.abs(a[3]! - b[3]!) / h);
    if (!withGround) worst = Math.max(worst, d);
    cells.push(`${withGround ? "with" : "without"} terrain and water ${(d * 100).toFixed(1)} %${d > LIMIT ? " OVER!" : ""}`);
  }
  console.log(`like silhouette ${view} 1:${SCALE} ${query.kind === "pose" ? query.pose : query.clip}: ${cells.join(" | ")}`);
}
process.exit(worst > LIMIT ? 1 : 0);

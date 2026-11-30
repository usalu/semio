/** 🎈 Measures the 3D envelope of the goofy bodies against the realistic bodies in every pose and in every clip at four instants (start, quarter, half, three quarters), with the measurement of `🧰️styled-model-preview.ts` (posed body soup, axis-aligned box per axis, deviation relative to the realistic extent).
 *
 * Run: `<bun> 🧰️goofy-volumes-envelope.ts [asset…]`; exit code 1 when a deviation exceeds the tolerance of the style. */
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const S = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(join(S, path));
const { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles, loadStyles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { poseSoup, surfacesAt } = await load("🔨️modules/🎨️depiction/🧊️axonometric/🧱️mesh/🟦️.ts");
const { Slots, frameDataOf } = await load("🔨️modules/🧊️volume/🧷️frames/🟦️.ts");
const { solidLook } = await load("🔨️modules/🧊️volume/🎨️looks/🟦️.ts");
const { longestArrowMm } = await load("🔨️modules/🎨️depiction/🏗️structural-view/🟦️.ts");

const ASSETS = ["standing-adult", "domestic-cat", "apple-tree", "cafe-chair", "city-car", "street-lamp"];
const selector = { kind: "scale", scale: { denominator: 50 } } as const;
const style = (await loadStyles(DEFAULT_CATALOG_ROOT)).map((e: any) => e.style).find((s: any) => s.id === "goofy");
type Box = number[];

function boxOf(a: any, query: unknown): Box {
  const state = evaluate(a, query, selector);
  const slots = new Slots();
  const frame = frameDataOf({ asset: a, views: ["light-solid"], theme: "light", mm: 0.05, longestMm: longestArrowMm(a.dimensions.heightM / 0.05), looks: { thermal: undefined, forces: undefined, moments: undefined, fixed: { "light-solid": solidLook("light", "light-solid", surfacesAt(a, 50, "body")) } }, slots }, state, {});
  const s = poseSoup(a, frame, slots.map, 50, "body");
  const b: Box = [Infinity, Infinity, Infinity, -Infinity, -Infinity, -Infinity];
  for (let t = 0; t < s.part.length; t++) {
    const p = s.parts[s.part[t]!]!;
    if (p.kind !== "solid" || p.role === "ground") continue;
    for (let c = 0; c < 3; c++) {
      const i = s.indices[3 * t + c]!;
      const v = [s.vertices[3 * i + 2]!, s.vertices[3 * i + 1]!, s.vertices[3 * i]!];
      for (let k = 0; k < 3; k++) { b[k] = Math.min(b[k]!, v[k]!); b[k + 3] = Math.max(b[k + 3]!, v[k]!); }
    }
  }
  return b;
}

let worst = 0;
let failures = 0;
for (const slug of process.argv.length > 2 ? process.argv.slice(2) : ASSETS) {
  const loaded = (await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, new Set([slug]))).loaded.find((l: any) => l.asset.id === slug);
  const asset = loaded.asset;
  const volume = (await readRendition(loaded.categoryFolder, loaded.folder, "goofy", DEFAULT_CATALOG_ROOT)).rendition.volumes["50"];
  const clone = structuredClone(asset);
  clone.volumes["50"] = { ...clone.volumes["50"], body: volume.body.map(({ swatch: _swatch, ...solid }: any) => solid), thermal: [], structure: [] };
  const queries: [string, unknown][] = asset.poses.map((p: any) => [p.id, { kind: "pose", pose: p.id }]);
  for (const clip of asset.clips ?? []) for (const f of [0, 0.25, 0.5, 0.75]) queries.push([`${clip.id}@${(clip.durationS * f).toFixed(2)}s`, { kind: "clip", clip: clip.id, timeS: clip.durationS * f }]);
  for (const [label, query] of queries) {
    const [styled, real] = [boxOf(clone, query), boxOf(asset, query)];
    const d = [0, 1, 2].map((a) => Math.max(Math.abs(styled[a]! - real[a]!), Math.abs(styled[a + 3]! - real[a + 3]!)) / (real[a + 3]! - real[a]!));
    const over = d.some((x) => x > style.envelope.tolerance);
    worst = Math.max(worst, ...d);
    if (over) failures++;
    console.log(`${slug} | ${label} | ${d.map((x) => (x * 100).toFixed(1)).join(" | ")} |${over ? " ENVELOPE!" : ""}`);
  }
}
console.log(`worst ${(worst * 100).toFixed(1)} %, over tolerance ${failures}`);
process.exit(failures === 0 ? 0 : 1);

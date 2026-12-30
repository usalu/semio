/** 🕳️ Lowest world point of every solid of one asset in every pose and at instants of every clip (at most 300 beside its keys), per scale: `$BUN ground.ts <slug> [--file <candidate 🔣️.json>] [--style <style>] [--step <s>] [--limit <m>] [--all] [--watch <solid id>]`.
 *
 * Lists every solid of the `body` list (of the styled rendition with `--style`) that passes the ground `Y = 0` by more than the limit (default 0.002 m), with `--all` the lowest solid of every state, with `--watch` the range of the lowest point of one solid over all states. Exit 1 on a miss.
 *
 * @see ../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts — `worldSolids`, the posed meshes this reads
 */
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";

const STAFFAGE = resolve(import.meta.dir, "../../../../../../..", "🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string) => import(join(STAFFAGE, path));
const { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { worldSolids } = await load("🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");

const slug = process.argv[2]!;
const flags = new Map<string, string>();
for (let i = 3; i < process.argv.length; i++) if (process.argv[i]!.startsWith("--")) flags.set(process.argv[i]!.slice(2), process.argv[i + 1]?.startsWith("--") === false ? process.argv[++i]! : "");
const limit = Number(flags.get("limit") ?? 0.002);
const step = Number(flags.get("step") ?? 0.1);
const loaded = (await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, new Set([slug]))).loaded.find((l: any) => l.asset.id === slug);
const asset = flags.has("file") ? JSON.parse(readFileSync(resolve(flags.get("file")!), "utf8")).asset : structuredClone(loaded.asset);
const style = flags.get("style");
if (style !== undefined) {
  const { rendition } = await readRendition(loaded.categoryFolder, loaded.folder, style, DEFAULT_CATALOG_ROOT);
  for (const scale of ["50", "100", "200", "500"]) {
    asset.volumes[scale] = { ...asset.volumes[scale], body: rendition.volumes[scale].body.map(({ swatch: _swatch, ...solid }: any) => solid) };
    const drawing = asset.representations[scale];
    if (drawing?.geometry !== undefined) asset.representations[scale] = { ...drawing, geometry: Object.fromEntries(Object.entries(drawing.geometry).map(([view, shapes]) => [view, (shapes as any[]).filter((shape) => shape.kind !== "body")])) };
  }
}
const queries: { readonly label: string; readonly query: unknown }[] = asset.poses.map((pose: { id: string }) => ({ label: `pose ${pose.id}`, query: { kind: "pose", pose: pose.id } }));
for (const clip of asset.clips ?? []) {
  const times = new Set<number>(clip.keys.map((key: { t: number }) => key.t));
  const every = Math.max(step, clip.durationS / 300);
  for (let k = 0; k * every <= clip.durationS + 1e-9; k++) times.add(Math.round(k * every * 1e6) / 1e6);
  for (const t of [...times].sort((a, b) => a - b)) queries.push({ label: `clip ${clip.id} t=${t}`, query: { kind: "clip", clip: clip.id, timeS: t } });
}
let misses = 0;
let worst = { y: Infinity, at: "" };
const watch = flags.get("watch");
const watched = { min: Infinity, max: -Infinity };
for (const scale of [50, 100, 200, 500]) {
  if (asset.volumes[scale]?.status !== "authored") continue;
  for (const { label, query } of queries) {
    const state = evaluate(asset, query, { kind: "scale", scale: { denominator: scale } });
    const lows = (worldSolids(asset, state.bones, scale) as readonly { id: string; texture?: boolean; positions: Float64Array }[]).map((solid) => {
      let y = Infinity;
      for (let k = 1; k < solid.positions.length; k += 3) y = Math.min(y, solid.positions[k]!);
      return { id: solid.id, y };
    }).sort((a, b) => a.y - b.y);
    for (const low of lows) if (low.id === watch) [watched.min, watched.max] = [Math.min(watched.min, low.y), Math.max(watched.max, low.y)];
    const below = lows.filter((low) => low.y < -limit);
    misses += below.length;
    if (lows[0] !== undefined && lows[0].y < worst.y) worst = { y: lows[0].y, at: `1:${scale} ${label} ${lows[0].id}` };
    if (below.length > 0) console.log(`1:${scale} ${label}: ${below.map((low) => `${low.id} ${(low.y * 1000).toFixed(1)}`).join(", ")}`);
    else if (flags.has("all")) console.log(`1:${scale} ${label}: lowest ${lows[0]?.id} ${((lows[0]?.y ?? 0) * 1000).toFixed(1)}`);
  }
}
console.log(`${slug}${style === undefined ? "" : ` / ${style}`}: ${queries.length} states per scale, lowest ${(worst.y * 1000).toFixed(1)} mm (${worst.at}), ${misses} solids below ${-limit * 1000} mm`);
if (watch !== undefined) console.log(`${watch}: lowest point between ${(watched.min * 1000).toFixed(1)} and ${(watched.max * 1000).toFixed(1)} mm`);
process.exit(misses > 0 ? 1 : 0);

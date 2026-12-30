/** 🔺️ Before and after of a change of the polygon union: every prepared shape of the modules under `BEFORE` (a copy of the staffage folder with the former union) against the current ones, by signed area and bounding box, with the time of both: `BEFORE=<folder> bun union-regress.ts <shard> <shards>`; `EVERY=n`, `POSES=n` sample. A difference above 10 square millimetres and 0.01 % of the area, or above 0.05 mm of the box, is listed. */
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const S = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const at = (root: string, path: string): Promise<any> => import(pathToFileURL(join(root, "🔨️modules", path)).href);
const files = await at(S, "🗂️catalog/📥️files/🟦️.ts");
const load = async (root: string) => ({ ...(await at(root, "🧮️evaluation/🟦️.ts")), ...(await at(root, "🎨️depiction/🧩️shapes/🟦️.ts")) });
const modules = [await load(process.env.BEFORE!), await load(S)];
const [shard, shards] = process.argv.slice(2, 4).map(Number) as [number, number];
const every = Number(process.env.EVERY ?? 1), limit = Number(process.env.POSES ?? 3);
const listed = new Set<string>(JSON.parse(await Bun.file(join(S, "🧫️fixtures/🧊️catalog-silhouette/🔣️.json")).text()).everyPose);
const styles = new Map<string, any>((await files.loadStyles()).map((entry: any) => [entry.style.id, entry.style]));
const paths = (await files.assetPathsFromFiles()).filter((entry: any, index: number) => index % every === 0 || listed.has(entry.folder)).filter((_: any, index: number) => index % shards === shard);
const measure = (rings: { x: number; y: number }[][]) => {
  let area = 0;
  const box = [Infinity, Infinity, -Infinity, -Infinity];
  for (const ring of rings) ring.forEach((p, i) => {
    const q = ring[(i + 1) % ring.length]!;
    area += (p.x * q.y - q.x * p.y) / 2;
    box[0] = Math.min(box[0]!, p.x); box[1] = Math.min(box[1]!, p.y); box[2] = Math.max(box[2]!, p.x); box[3] = Math.max(box[3]!, p.y);
  });
  return { area: Math.abs(area), box };
};
const total = { assets: 0, views: 0, differences: 0, onlyBeforeFailed: 0, nowFails: 0 };
const seconds = [0, 0];
for (const entry of paths) {
  const loaded = await files.readStreamedAsset(entry);
  const { asset } = loaded;
  total.assets++;
  const drawings: any[] = [undefined];
  for (const id of await files.availableStyles(loaded.categoryFolder, asset.id)) {
    const document = id === "realistic" ? null : await files.readRendition(loaded.categoryFolder, asset.id, id);
    if (document !== null) drawings.push({ style: styles.get(id), rendition: document.rendition });
  }
  const step = Math.ceil(asset.poses.length / limit);
  const poses = asset.poses.filter((pose: any, index: number) => index % step === 0 || pose.id === asset.presentation.defaultPose);
  for (const styling of drawings) for (const denominator of [50, 100, 200, 500]) for (const { id: pose } of poses) {
    const where = `${asset.id} ${styling?.style.id ?? "realistic"} 1:${denominator} ${pose}`;
    const views = modules.map((m: any, which) => {
      const started = performance.now();
      try {
        const state = m.evaluateDrawing(asset, { kind: "pose", pose }, { kind: "scale", scale: { denominator } }, styling);
        return ["elevation", "front", "plan"].map((view) => m.prepare(state, view, m.sourceOf(state), 1000 / denominator).map((p: any) => [p.shape.id, measure(p.rings)]));
      } catch (error) { return String(error).slice(0, 160); } finally { seconds[which]! += (performance.now() - started) / 1000; }
    });
    const [was, is] = views as any[];
    if (typeof is === "string") { total.nowFails++; console.log(`NOW FAILS ${where}: ${is}`); continue; }
    if (typeof was === "string") { total.onlyBeforeFailed++; console.log(`now draws ${where}`); continue; }
    is.forEach((rows: any[], v: number) => {
      total.views++;
      const bad = rows.length !== was[v].length ? ["other shapes"] : rows.flatMap(([id, a]: any, i: number) => {
        const [old, b] = was[v][i];
        const area = Math.abs(a.area - b.area), box = Math.max(0, ...a.box.map((x: number, k: number) => (x === b.box[k] ? 0 : Math.abs(x - b.box[k]))));
        return id !== old ? [`order ${old}/${id}`] : (area > 1e-5 && area > 1e-4 * b.area) || box > 5e-5 ? [`${id} area ${b.area.toExponential(3)} -> ${a.area.toExponential(3)} box ${(box * 1000).toFixed(3)} mm`] : [];
      });
      if (bad.length > 0) { total.differences++; console.log(`DIFFERS ${where} ${["elevation", "front", "plan"][v]}: ${bad.slice(0, 3).join("; ")}`); }
    });
  }
}
console.log(`TOTAL ${JSON.stringify(total)} seconds before ${seconds[0]!.toFixed(1)} now ${seconds[1]!.toFixed(1)}`);

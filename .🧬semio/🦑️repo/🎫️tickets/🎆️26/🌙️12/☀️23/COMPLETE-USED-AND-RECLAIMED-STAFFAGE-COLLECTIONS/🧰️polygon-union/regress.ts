/** 🔺️ Before and after of the drawings around the polygon union: the prepared shapes of the modules under `BEFORE` (a copy of the staffage folder from before the change) and of the current ones, compared as geometry: the same shapes in the same order, and every ring vertex of one within `LIMIT_MM` (paper) of the boundary of the other.
 *
 * `BEFORE=<folder> EVERY=10 ASSETS=a,b POSES=3 bun regress.ts <shard> <shards>` */
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const S = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const at = (root: string, path: string): Promise<any> => import(pathToFileURL(join(root, "🔨️modules", path)).href);
const files = await at(S, "🗂️catalog/📥️files/🟦️.ts");
const load = async (root: string) => ({ ...(await at(root, "🧮️evaluation/🟦️.ts")), ...(await at(root, "🎨️depiction/🧩️shapes/🟦️.ts")), ...(await at(root, "🦴️rig/🟦️.ts")) });
const [was, is] = [await load(process.env.BEFORE!), await load(S)];
const styles = new Map<string, any>((await files.loadStyles()).map((entry: any) => [entry.style.id, entry.style]));
const [shard, shards] = process.argv.slice(2, 4).map(Number) as [number, number];
const defaultOnly = process.argv.includes("--default-only");
const every = Number(process.env.EVERY ?? 1), extra = process.env.ASSETS?.split(",") ?? [], limit = Number(process.env.POSES ?? Infinity);
const LIMIT_MM = 1e-4;
/** 📏️ The farthest a vertex of the rings `a` lies from the boundary of the rings `b` (bounded search). */
function apart(a: any[][], b: any[][]): number {
  const segments = b.flatMap((ring) => ring.map((p, i) => [p, ring[(i + 1) % ring.length]] as const));
  let worst = 0;
  for (const ring of a) for (const p of ring) {
    let least = Infinity;
    for (const [u, v] of segments) {
      const dx = v.x - u.x, dy = v.y - u.y, t = Math.max(0, Math.min(1, ((p.x - u.x) * dx + (p.y - u.y) * dy) / (dx * dx + dy * dy || 1)));
      least = Math.min(least, Math.hypot(u.x + dx * t - p.x, u.y + dy * t - p.y));
      if (least <= worst) break;
    }
    worst = Math.max(worst, least);
  }
  return worst;
}
const spent = { before: 0, after: 0 };
const timed = <T>(side: "before" | "after", run: () => T): T => { const start = performance.now(); try { return run(); } finally { spent[side] += performance.now() - start; } };
const paths = (await files.assetPathsFromFiles()).filter((entry: any, index: number) => index % every === 0 || extra.includes(entry.folder)).filter((_: any, index: number) => index % shards === shard);
const total = { assets: 0, views: 0, identical: 0, within: 0, ringCount: 0, failures: 0, errorsBefore: 0, worstMm: 0 };
for (const entry of paths) {
  const loaded = await files.readStreamedAsset(entry);
  const { asset } = loaded;
  total.assets++;
  const drawings: any[] = [{ id: "realistic", styling: undefined }];
  for (const id of await files.availableStyles(loaded.categoryFolder, asset.id)) {
    const document = id === "realistic" ? null : await files.readRendition(loaded.categoryFolder, asset.id, id);
    if (document !== null) drawings.push({ id, styling: { style: styles.get(id), rendition: document.rendition } });
  }
  const step = Math.ceil(asset.poses.length / limit);
  const poses = asset.poses.filter((pose: any, index: number) => (defaultOnly ? pose.id === asset.presentation.defaultPose : step <= 1 || index % step === 0 || pose.id === asset.presentation.defaultPose));
  for (const { id, styling } of drawings) {
    for (const denominator of [50, 100, 200, 500]) {
      for (const { id: pose } of poses) {
        const draw = (modules: any, state: any, view: string): any[] => modules.prepare(state, view, modules.sourceOf(state), 1000 / denominator).map((p: any) => [p.shape.id, p.closed, p.rings]);
        const evaluated = (modules: any): any => modules.evaluateDrawing(asset, { kind: "pose", pose }, { kind: "scale", scale: { denominator } }, styling);
        let state: any, next: any;
        const name = `${asset.id} ${id} 1:${denominator} ${pose}`;
        try { state = timed("before", () => evaluated(was)); } catch { total.errorsBefore++; continue; }
        try { next = timed("after", () => evaluated(is)); } catch (error) { total.failures++; console.log(`FAIL ${name} ${String(error).slice(0, 200)}`); continue; }
        for (const view of ["elevation", "front", "plan"] as const) {
          let before: any[], after: any[];
          try { before = timed("before", () => draw(was, state, view)); } catch { total.errorsBefore++; continue; }
          try { after = timed("after", () => draw(is, next, view)); } catch (error) { total.failures++; console.log(`FAIL ${name} ${view} ${String(error).slice(0, 200)}`); continue; }
          total.views++;
          if (JSON.stringify(before) === JSON.stringify(after)) { total.identical++; continue; }
          if (JSON.stringify(before.map((r) => [r[0], r[1]])) !== JSON.stringify(after.map((r) => [r[0], r[1]]))) { total.failures++; console.log(`FAIL ${name} ${view}: shapes or order`); continue; }
          let worst = 0;
          before.forEach((row, k) => {
            const [a, b] = [row[2], after[k]![2]];
            if (JSON.stringify(a) === JSON.stringify(b)) return;
            if (a.length !== b.length) { total.ringCount++; console.log(`RINGS ${name} ${view} ${row[0]} ${a.length} -> ${b.length}`); }
            worst = Math.max(worst, apart(a, b), apart(b, a));
          });
          total.worstMm = Math.max(total.worstMm, worst);
          if (worst <= LIMIT_MM) total.within++;
          else { total.failures++; console.log(`FAIL ${name} ${view}: ${worst} mm`); }
        }
      }
    }
  }
  console.log(`done ${total.assets}/${paths.length} ${asset.id}`);
}
console.log(`TOTAL ${JSON.stringify(total)} ms ${JSON.stringify(spent)}`);

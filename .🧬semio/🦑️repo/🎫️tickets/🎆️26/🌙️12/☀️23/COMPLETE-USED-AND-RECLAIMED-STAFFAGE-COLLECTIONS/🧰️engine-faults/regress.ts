/** 🛡️ Before and after of the drawings: the prepared shapes (ids in paint order, `closed`, rings) of the modules under `BEFORE` (a copy of the staffage folder from before the change) and of the current ones.
 *
 * `BEFORE=<folder> bun regress.ts <shard> <shards> [--default-only]`; `EVERY=n` takes every n-th asset, `ASSETS=a,b` adds those, `POSES=n` samples about n poses. A view is `turned` when a drawn bone is turned by more than 30 degrees against both the rest and the default pose. A difference in the default pose or a view without a turn is listed. */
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
const AXIS = { elevation: 2, front: 0, plan: 1 } as const, COS = Math.cos(Math.PI / 6);
const paths = (await files.assetPathsFromFiles()).filter((entry: any, index: number) => index % every === 0 || extra.includes(entry.folder)).filter((_: any, index: number) => index % shards === shard);
const total = { assets: 0, views: 0, defaults: 0, still: 0, turned: 0, turnedChanged: 0, failures: 0, errors: 0 };
for (const entry of paths) {
  const loaded = await files.readStreamedAsset(entry);
  const { asset } = loaded;
  total.assets++;
  const drawings: any[] = [{ id: "realistic", styling: undefined }];
  for (const id of await files.availableStyles(loaded.categoryFolder, asset.id)) {
    const document = id === "realistic" ? null : await files.readRendition(loaded.categoryFolder, asset.id, id);
    if (document !== null) drawings.push({ id, styling: { style: styles.get(id), rendition: document.rendition } });
  }
  const rest = is.restFrames(asset.rig);
  const frames = (pose: string): any => { const sample = is.sampleOf(asset, { kind: "pose", pose }); return is.solveChain(asset.rig, sample.offsets, sample.root); };
  const home = frames(asset.presentation.defaultPose);
  const step = Math.ceil(asset.poses.length / limit);
  const poses = asset.poses.filter((pose: any, index: number) => (defaultOnly ? pose.id === asset.presentation.defaultPose : step <= 1 || index % step === 0 || pose.id === asset.presentation.defaultPose));
  let changed = 0;
  for (const { id, styling } of drawings) {
    for (const denominator of [50, 100, 200, 500]) {
      for (const { id: pose } of poses) {
        const draw = (modules: any, state: any, view: string): string => JSON.stringify(modules.prepare(state, view, modules.sourceOf(state), 1000 / denominator).map((p: any) => [p.shape.id, p.closed, p.rings]));
        const evaluated = (modules: any): any => modules.evaluateDrawing(asset, { kind: "pose", pose }, { kind: "scale", scale: { denominator } }, styling);
        const now = frames(pose);
        let state: any, next: any;
        try { state = evaluated(was); next = evaluated(is); } catch { total.errors++; continue; }
        for (const view of ["elevation", "front", "plan"] as const) {
          let before: string, after: string;
          try { before = draw(was, state, view); } catch { total.errors++; continue; }
          try { after = draw(is, next, view); } catch (error) { total.failures++; console.log(`FAIL ${asset.id} ${id} 1:${denominator} ${pose} ${view} ${String(error).slice(0, 200)}`); continue; }
          const i = AXIS[view];
          const turned = state.shapes[view].some(({ shape }: any) => shape.role !== "ground" && rest[shape.bone] !== undefined && [rest, home].every((reference: any) => { const a = now[shape.bone].frame, b = reference[shape.bone].frame; return a.u[i] * b.u[i] + a.v[i] * b.v[i] + a.w[i] * b.w[i] < COS; }));
          const isDefault = pose === asset.presentation.defaultPose;
          total.views++;
          if (isDefault) total.defaults++;
          if (turned) total.turned++; else total.still++;
          if (before === after) continue;
          if (isDefault || !turned) {
            total.failures++;
            const old = new Map((JSON.parse(before) as any[]).map((row) => [row[0], JSON.stringify(row)]));
            const rows = JSON.parse(after) as any[];
            const differing = rows.filter((row) => old.get(row[0]) !== JSON.stringify(row)).map((row) => (old.has(row[0]) ? "changed " : "appeared ") + row[0]);
            console.log(`FAIL ${asset.id} ${id} 1:${denominator} ${pose} ${view}: ${differing.slice(0, 6).join(", ") || "order"} (${differing.length})`);
          } else { total.turnedChanged++; changed++; }
        }
      }
    }
  }
  console.log(`done ${total.assets}/${paths.length} ${asset.id} changed-turned-views ${changed}`);
}
console.log(`TOTAL ${JSON.stringify(total)}`);

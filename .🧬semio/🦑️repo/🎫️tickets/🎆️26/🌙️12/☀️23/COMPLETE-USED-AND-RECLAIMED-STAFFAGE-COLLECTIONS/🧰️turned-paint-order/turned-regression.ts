/** 🛡️ Regression proof of the turned paint order: the orders of the previous depth module (`before.ts`) and of the current one for every asset, drawing, scale, pose and view.
 *
 * `bun turned-regression.ts <shard> <shards> [--order <module>]`; `ASSETS=a,b` checks those assets instead of the shard, `POSES=n` samples about n evenly spaced poses (and the default pose) of assets with more. A view is `turned` when a drawn bone is turned by more than 30 degrees against both the rest and the default pose (computed here from the rig, not from the module).
 * A difference in the default pose or in a view without a turn is a failure and is listed; differences in turned views are counted per asset.
 */
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { VIEWS, drawings, files, itemsOf, load } from "./common.ts";

const { evaluateDrawing, sampleOf } = await load("🧮️evaluation/🟦️.ts");
const { solveChain, restFrames } = await load("🦴️rig/🟦️.ts");
const at = process.argv.indexOf("--order");
const { depthOrder } = at > 0 ? await import(pathToFileURL(resolve(process.argv[at + 1]!)).href) : await load("🎨️depiction/🧊️depth/🟦️.ts");
const { depthOrder: previous } = await import("./before.ts");
const [shard, shards] = process.argv.slice(2, 4).map(Number) as [number, number];
const AXIS = { elevation: 2, front: 0, plan: 1 } as const;
const COS = Math.cos(Math.PI / 6);
const only = process.env.ASSETS?.split(",");
const LIMIT = Number(process.env.POSES ?? Infinity);
const posesOf = (asset: any): any[] => { const step = Math.ceil(asset.poses.length / LIMIT); return step <= 1 ? asset.poses : asset.poses.filter((pose: any, index: number) => index % step === 0 || pose.id === asset.presentation.defaultPose); };
const paths = (await files.assetPathsFromFiles()).filter((entry: any, index: number) => (only === undefined ? index % shards === shard : only.includes(entry.folder)));
const total = { assets: 0, views: 0, defaults: 0, still: 0, turned: 0, turnedChanged: 0, failures: 0, errors: 0 };
for (const entry of paths) {
  const loaded = await files.readStreamedAsset(entry);
  const { asset } = loaded;
  total.assets++;
  const rest = restFrames(asset.rig);
  const frames = (pose: string): any => { const sample = sampleOf(asset, { kind: "pose", pose }); return solveChain(asset.rig, sample.offsets, sample.root); };
  const home = frames(asset.presentation.defaultPose);
  let changed = 0;
  if (posesOf(asset).length < asset.poses.length) console.log(`SAMPLED ${asset.id} ${posesOf(asset).length} of ${asset.poses.length} poses`);
  let list: any[] = [];
  try { list = await drawings(loaded); } catch (error) { total.errors++; console.log(`ERROR ${asset.id}: ${String(error).slice(0, 200)}`); continue; }
  for (const { id, styling } of list) {
    for (const denominator of [50, 100, 200, 500]) {
      for (const { id: pose } of posesOf(asset)) {
        let state: any;
        const now = frames(pose);
        try { state = evaluateDrawing(asset, { kind: "pose", pose }, { kind: "scale", scale: { denominator } }, styling); } catch { continue; }
        for (const view of VIEWS) {
          let items: any[];
          try { items = itemsOf(state, view); } catch (error) { total.errors++; console.log(`ERROR ${asset.id} ${id} 1:${denominator} ${pose} ${view}: ${(error as Error).name}`); continue; }
          const i = AXIS[view];
          const turned = items.some(({ shape }: any) => shape.role !== "ground" && rest[shape.bone] !== undefined && [rest, home].every((reference) => { const a = now[shape.bone].frame, b = reference[shape.bone].frame; return a.u[i] * b.u[i] + a.v[i] * b.v[i] + a.w[i] * b.w[i] < COS; }));
          const same = previous(state, view, items).join() === depthOrder(state, view, items).join();
          total.views++;
          const isDefault = pose === asset.presentation.defaultPose;
          if (isDefault) total.defaults++;
          if (turned) total.turned++; else total.still++;
          if (same) continue;
          if (isDefault || !turned) { total.failures++; console.log(`FAIL ${asset.id} ${id} 1:${denominator} ${pose} ${view}`); }
          else { total.turnedChanged++; changed++; }
        }
      }
    }
  }
  console.log(`done ${total.assets}/${paths.length} ${asset.id} changed-turned-views ${changed}`);
}
console.log(`TOTAL ${JSON.stringify(total)}`);

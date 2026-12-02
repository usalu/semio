/** 🧍️ The frames of the bones of assets in their default pose (origin and the axes u, v, w in world metres: ahead, up, left), which the board of the figures in action (`humans-board.py`) ranks its washes by: what is nearer to the viewer in the default pose is painted later.
 * Run: `repo capacity run --memory=1500 --cpu=1 -- <bun> 🧰️aquarell/pose-b.ts <slug> …` writes `🗑️generated/aquarell/frames/<slug>.pose.json`.
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const S = resolve(HERE, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(join(S, path));
const { loadCatalogFromFiles } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");

const out = join(HERE, "../🗑️generated/aquarell/frames");
mkdirSync(out, { recursive: true });
const slugs = process.argv.slice(2);
for (const { asset } of (await loadCatalogFromFiles(undefined, undefined, new Set(slugs))).loaded) {
  const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: 50 } });
  const vec = (v: { x: number; y: number; z: number }): number[] => [v.x, v.y, v.z];
  const bones = Object.fromEntries(Object.entries(state.bones).map(([id, bone]: [string, any]) => [id, { o: vec(bone.frame.o), u: vec(bone.frame.u), v: vec(bone.frame.v), w: vec(bone.frame.w) }]));
  writeFileSync(join(out, `${asset.id}.pose.json`), JSON.stringify({ asset: asset.id, pose: asset.presentation.defaultPose, bones }));
  console.log(`${asset.id}: ${asset.presentation.defaultPose}, ${Object.keys(bones).length} bones`);
}

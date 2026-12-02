/** 📏️ The ruler of an aquarell modeller: prints, for one asset, the rest frames of its bones in the world and, per scale, every realistic body solid with its bone and its box at rest (read for extents, bone placement and pivots only), plus the realistic 2D boxes of the default pose.
 * Run: `<bun> 🧰️aquarell/📏️ruler.ts <slug> [scale]`
 */
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const HERE = dirname(fileURLToPath(import.meta.url));
const S = resolve(HERE, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const load = (path: string): Promise<any> => import(join(S, path));
const { loadCatalogFromFiles } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { restBounds } = await load("🔨️modules/🧊️volume/📦️bounds/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");

const [slug, only] = process.argv.slice(2);
const asset = (await loadCatalogFromFiles(undefined, undefined, new Set([slug]))).loaded.find((l: any) => l.asset.id === slug).asset;
const f = (n: number): string => n.toFixed(3);
console.log(`== ${slug} default pose ${asset.presentation.defaultPose} dims ${JSON.stringify(asset.dimensions)}`);
const probe = (bone: string, at: number[]): number[] | null => {
  const b = restBounds(asset, [{ id: "p", kind: "ellipsoid", bone, material: asset.materials[0].id, role: "body", tone: 0.5, radii: [0.0005, 0.0005, 0.0005], transform: { translation: at } }], 50);
  return b === null ? null : [0, 1, 2].map((a) => (b.min[a] + b.max[a]) / 2);
};
console.log("-- bones: world origin (x ahead, y up, z left), u, v, w");
for (const bone of asset.rig.bones) {
  const o = probe(bone.id, [0, 0, 0])!;
  const axis = (d: number[]): string => { const p = probe(bone.id, d.map((c) => c * 0.1))!; return `[${p.map((c, a) => ((c - o[a]!) * 10).toFixed(2)).join(",")}]`; };
  console.log(`${bone.id.padEnd(22)} o [${o.map(f).join(", ")}] len ${f(bone.lengthM)} u${axis([1, 0, 0])} v${axis([0, 1, 0])} w${axis([0, 0, 1])}`);
}
for (const scale of ["50", "100", "200", "500"]) {
  if (only !== undefined && only !== scale) continue;
  const volume = asset.volumes[scale];
  const all = restBounds(asset, volume.body, Number(scale));
  console.log(`-- 1:${scale} body ${volume.body.length} solids, rest box x ${f(all.min[0])}..${f(all.max[0])} y ${f(all.min[1])}..${f(all.max[1])} z ${f(all.min[2])}..${f(all.max[2])}`);
  for (const solid of volume.body) {
    const b = restBounds(asset, [solid], Number(scale));
    console.log(`${solid.bone.padEnd(18)} ${solid.id.padEnd(34)} ${solid.kind.padEnd(9)} ${String(solid.material).padEnd(18)} ${solid.role.padEnd(8)} ${b === null ? "ground" : `x ${f(b.min[0])}..${f(b.max[0])} y ${f(b.min[1])}..${f(b.max[1])} z ${f(b.min[2])}..${f(b.max[2])}`}${solid.weights ? " weights" : ""}${solid.repeat ? " repeat" : ""}`);
  }
  const rep = asset.representations[scale];
  const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: Number(scale) } });
  for (const view of ["elevation", "front", "plan"]) {
    const pts = state.shapes[view].filter((s: any) => s.shape.role !== "ground").flatMap((s: any) => s.rings.flat());
    const xs = pts.map((p: any) => p.x), ys = pts.map((p: any) => p.y);
    console.log(`   2D ${view} default pose box x ${f(Math.min(...xs))}..${f(Math.max(...xs))} y ${f(Math.min(...ys))}..${f(Math.max(...ys))} range ${JSON.stringify(rep.validRange)} shapes ${rep.geometry[view].length}`);
  }
}

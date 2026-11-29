/** 🔬️ Probe of the mesh outline on the body of an asset: probe.ts <id> <scale> prints per pose and view the solids, triangles, rings of `projectedOutline`, the points of their union per bone and the time of the outline (the connectivity of a mesh is built once) and of the union. */
import { assetPathsFromFiles, readStreamedAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { worldSolids, project } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { unionPolygons } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🔺️polygon/🟦️.ts";
import { meshTopology, projectedOutline } from "../../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";

const [id, scaleArg] = process.argv.slice(2) as [string, string];
const asset = (await readStreamedAsset((await assetPathsFromFiles()).find((e) => e.folder === id)!)).asset;
const TOPOLOGY = new Map<string, ReturnType<typeof meshTopology>>();
const MAPS = { elevation: [1, 0, 0, 0, 0, 1, 0, 0], front: null, plan: null } as Record<string, number[] | null>;
for (const view of ["elevation", "front", "plan"] as const) {
  const [a, b, c] = [project(view, 1, 0, 0), project(view, 0, 1, 0), project(view, 0, 0, 1)];
  MAPS[view] = [a.x, b.x, c.x, 0, a.y, b.y, c.y, 0];
}
for (const pose of asset.poses) {
  const state: any = evaluate(asset, { kind: "pose", pose: pose.id });
  const solids = worldSolids(asset, state.bones, Number(scaleArg)) as any[];
  for (const view of ["elevation", "front", "plan"] as const) {
    for (const s of solids) if (!TOPOLOGY.has(s.id)) TOPOLOGY.set(s.id, meshTopology(s.positions, s.indices));
    const start = performance.now();
    let [rings, tris, fallback, points, unions] = [0, 0, 0, 0, 0];
    const byBone = new Map<string, { x: number; y: number }[][]>();
    for (const s of solids) {
      if (s.slender || s.texture) continue;
      const topology = TOPOLOGY.get(s.id)!;
      const out = projectedOutline(topology, s.positions, MAPS[view]!);
      tris += topology.triangles;
      rings += out.length;
      fallback += out.filter((r) => r.length === 6).length;
      const list = byBone.get(s.bone) ?? [];
      for (const r of out) list.push(Array.from({ length: r.length / 2 }, (_, i) => ({ x: r[2 * i]!, y: r[2 * i + 1]! })));
      byBone.set(s.bone, list);
    }
    const mid = performance.now();
    for (const list of byBone.values()) { const u = unionPolygons(list); unions += u.length; points += u.reduce((n, r) => n + r.length, 0); }
    console.log(`${id} 1:${scaleArg} ${pose.id} ${view}: ${solids.length} solids ${tris} triangles -> ${rings} rings (${fallback} triangles) -> ${unions} outlines of ${points} points on ${byBone.size} bones; outline ${(mid - start).toFixed(0)} ms (topology kept), union ${(performance.now() - mid).toFixed(0)} ms`);
  }
}

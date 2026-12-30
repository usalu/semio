/** 🧪️ Test vectors of the f01 helpers for a third-party check: `node vectors.ts <out.json>` writes, for the horse chestnut at 1:50, the crown masses as world meshes with the places `hullSites` found on them, the twigs of `carriers` with the mass each one serves, and the zones of `zoned`; `check.py` judges them with numpy.
 *
 * @see ./check.py — the check
 * @see ./lib.ts — what is checked
 */
import { writeFileSync } from "node:fs";
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { add, cross, mul, world, type Vec } from "../kit/🟦️.ts";
import { readTubes } from "../m03/lib.ts";
import { carriers, hullSites, zoned } from "./lib.ts";

const plant = readTubes("horse-chestnut");
const level = plant.levels[50];
const body = plant.asset.volumes["50"].status === "authored" ? plant.asset.volumes["50"].body : [];
const meshOf = (solid: VolumeSolid): { readonly vertices: Vec[]; readonly triangles: number[][] } => {
  const s = solid as unknown as { vertices: Vec[]; triangles: number[][]; transform?: { translation?: Vec; rotation?: readonly number[]; scale?: Vec } };
  const q = s.transform?.rotation;
  const spun = (v: Vec): Vec => { if (q === undefined) return v; const u: Vec = [q[0]!, q[1]!, q[2]!]; const t = mul(cross(u, v), 2); return add(add(v, mul(t, q[3]!)), cross(u, t)); };
  const k = s.transform?.scale ?? [1, 1, 1];
  return { vertices: s.vertices.map((v) => world(plant.frames[solid.bone]!, add(spun([v[0] * k[0], v[1] * k[1], v[2] * k[2]]), s.transform?.translation ?? [0, 0, 0]))), triangles: s.triangles };
};
const leafy = (m: { readonly material: string }): boolean => m.material.startsWith("chestnut-leaf");
const sinkM = 0.08;
const sites = hullSites(plant, 50, { seed: "test", each: 2, sinkM, pick: leafy }).slice(0, 60);
const meshes = Object.fromEntries(body.filter((solid) => solid.kind === "polyhedron" && level.masses.some((m) => m.id === solid.id)).map((solid) => [solid.id, meshOf(solid)]));
const limbs = level.wood.filter((w) => !w.id.startsWith("tw-"));
const twigs = carriers(plant, 50, limbs, { seed: "test", deeper: 0.3, tipRadiusM: 0.009, pick: leafy });
const zones = zoned(plant, { id: "leaves", title: { en: "Leaves", de: "Laub" }, material: "chestnut-leaf-sun" }, [{ id: "a", title: { en: "a", de: "a" }, share: 0.3 }, { id: "b", title: { en: "b", de: "b" }, share: 0.7 }]);
writeFileSync(process.argv[2]!, JSON.stringify({
  sinkM,
  masses: level.masses.map((m) => ({ id: m.id, material: m.material, centre: m.centre, axes: m.axes, radii: m.radii })),
  meshes,
  sites: sites.map((site) => ({ mass: site.key.split("/")[1], p: site.p, d: site.out })),
  axes: limbs.map((w) => ({ path: w.path, radii: w.radii })),
  carriers: twigs.map((t) => ({ mass: t.key.split("/")[2], path: t.path, radii: t.radii })),
  zones: zones.map((tissue) => ({ id: tissue.id, ids: tissue.ids })),
}));
console.log(process.argv[2], sites.length, "sites,", twigs.length, "carriers,", zones.map((tissue) => tissue.ids!.length).join(" + "), "zoned masses");

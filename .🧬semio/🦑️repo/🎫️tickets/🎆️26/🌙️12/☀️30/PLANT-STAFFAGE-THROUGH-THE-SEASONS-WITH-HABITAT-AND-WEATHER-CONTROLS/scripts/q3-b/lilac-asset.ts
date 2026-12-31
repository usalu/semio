/** 💜️ The authored body of the common lilac, reworked in place: `node lilac-asset.ts`. The seven stems become curved, tapering lines that leave the stool a hand apart and sway a little (they were ruled capsules from one point); every leaf lobe becomes an irregular tuft, a little smaller (they were smooth ellipsoids, drawn as discs); the shaded inner masses lose their hatch and lie behind the lobes; the ball of leaves on the stool becomes a low flat tuft of sucker leaves; the panicles stand upright on the outer faces of the lobes, where a lilac carries them, instead of inside.
 * @see ./asset.ts — the tools */
import { add, cross, mul, readPlant, rnd, sub, sway, unit, UP, type Vec } from "../kit/🟦️.ts";
import { authored, axesOf, behind, bind, fit, loft, out, readDoc, reshape, spans, tuft, writeDoc } from "./asset.ts";

const plant = readPlant("common-lilac");
const doc = readDoc("common-lilac");
const table = authored("common-lilac");
const PER = 6;

for (const scale of ["50", "100", "200", "500"]) {
  const body = doc.asset.volumes[scale]!.body;
  const rows = table[scale]!;
  const byId = new Map(body.map((s) => [s.id, s]));
  const bound = new Set<string>();
  for (let n = 1; n <= 7; n++) {
    const [a, b] = [rows[`s${n}-a`], rows[`s${n}-b`]];
    if (a === undefined) continue;
    const fa = plant.frames[a.bone]!;
    const joints: Vec[] = [out(fa, a.p0!), out(fa, a.p1!), ...(b === undefined ? [] : [out(plant.frames[b.bone]!, b.p1!)])];
    const lean = unit([joints[1]![0] - joints[0]![0], 0, joints[1]![2] - joints[0]![2]]);
    const foot = add(joints[0]!, mul(lean, 0.09));
    const side = unit(cross(unit(sub(joints[1]!, joints[0]!)), UP));
    spans([foot, ...joints.slice(1)], PER).forEach((stations, k) => {
      const row = k === 0 ? a : b!;
      const bow = (0.03 + 0.03 * rnd(`lilac/s${n}/${k}`)) * (rnd(`lilac/s${n}/${k}/side`) < 0.5 ? -1 : 1);
      const path = stations.map((p, i) => add(p, mul(side, bow * Math.sin((Math.PI * i) / PER))));
      const solid = byId.get(`s${n}-${k === 0 ? "a" : "b"}`)!;
      reshape(solid, loft(plant.frames[row.bone]!, path, path.map((_, i) => row.r0! * (k === 0 && i === 0 ? 1.25 : 1) + (row.r1! - row.r0!) * (i / PER))));
      bound.add(solid.id);
    });
  }
  const lobes = Object.entries(rows).filter(([, row]) => row.kind === "ellipsoid");
  for (const [id, row] of lobes) {
    const frame = plant.frames[row.bone]!;
    const [x, y] = axesOf(frame, row);
    const core = id.includes("core");
    const low = id.includes("suckers");
    const k: Vec = low ? [0.46, 0.32, 0.46] : core ? [0.86, 0.86, 0.86] : id.endsWith("-mid") ? [1, 1.06, 1] : [0.9, 0.95, 0.9];
    const centre = add(out(frame, row.translation!), low ? [0, -row.radii![1] * 0.62, 0] : [0, 0, 0]);
    reshape(byId.get(id)!, tuft(frame, centre, x, y, [row.radii![0] * k[0], row.radii![1] * k[1], row.radii![2] * k[2]], `lilac/${id}`, { broad: low ? 0.5 : 0.36, fine: 0.03, segments: 32, rings: 16 }));
    bound.add(id);
  }
  const pans = Object.entries(rows).filter(([, row]) => row.material === "lilac-flower");
  const seen = new Map<string, number>();
  for (const [id, row] of pans) {
    const frame = plant.frames[row.bone]!;
    const hosts = lobes.filter(([lobe, r]) => r.bone === row.bone && !lobe.includes("core"));
    const k = seen.get(row.bone) ?? 0;
    seen.set(row.bone, k + 1);
    const [, host] = hosts[k % hosts.length]!;
    const centre = out(frame, host.translation!);
    const [x, y, z] = axesOf(frame, host);
    const away = unit([centre[0], 0, centre[2]]);
    const turned = k * 2.4 + rnd(`lilac/${id}/az`) * 1.2;
    const d = unit(add(add(mul(away, 0.55 + 0.5 * Math.cos(turned)), mul(cross(away, UP), 0.8 * Math.sin(turned))), mul(UP, 0.75 + 0.3 * sway(`lilac/${id}/up`))));
    const reach = 1 / Math.hypot(...[x, y, z].map((axis, i) => (d[0] * axis[0] + d[1] * axis[1] + d[2] * axis[2]) / (host.radii![i]! * 0.87)));
    const length = Math.hypot(...sub(row.p1!, row.p0!));
    const axis = unit(add(mul(d, 0.45), mul(UP, 0.75)));
    const foot = add(centre, mul(d, reach * 0.82));
    reshape(byId.get(id)!, loft(frame, [foot, add(foot, mul(axis, length * 0.45)), add(foot, mul(axis, length * 1.15))], [row.r0! * 0.9, row.r0! * 0.8, row.r1!]));
    bound.add(id);
  }
  bind(doc, scale, bound);
  fit(doc, scale, bound, plant.frames);
  behind(doc, scale, lobes.map(([id]) => id).filter((id) => id.includes("core")), 2.5);
}
writeDoc("common-lilac", doc);
const again = readPlant("common-lilac");
const pts = again.levels[50].masses.flatMap((m) => [-1, 1].flatMap((s) => [0, 1, 2].map((i) => add(m.centre, mul(m.axes[i]!, s * m.radii[i]!)))));
console.log("extent x", Math.min(...pts.map((p) => p[0])).toFixed(2), Math.max(...pts.map((p) => p[0])).toFixed(2), "y", Math.max(...pts.map((p) => p[1])).toFixed(2), "z", Math.min(...pts.map((p) => p[2])).toFixed(2), Math.max(...pts.map((p) => p[2])).toFixed(2), JSON.stringify(doc.asset.dimensions));

/** 🪝️ Estimate of what hangs in the air, without the engine: `node hang.ts <asset|season.json> [scale] [--why] [--masses]` (`--masses` tells at which size the crown masses let go of the wood that every stage shows; `--why` adds how far the first loose solids of a part are from what is attached). Every solid is a cloud of points with radii (axes every 4 cm, surfaces of round bodies, corners, edge middles and face centres of meshes, corners of sheets); two solids touch when two of their points come within their radii, the printable feature and 3 cm of sampling slack. For every eighth of every stage the part solids the stage shows (share by the engine's hash rank; a crown mass shrinks with the size of its tissue and two masses touch when their ellipsoids overlap along the line between their centres, organs are left at full size) must be reached from the wood of the asset, from a crown mass of a tissue shown whole (a mass is the ellipsoid the kit reads it as), or from the ground. It is coarser than the real check (`proof.sh … check`) and exists to find gross faults between two proofs: a twig beside its branch, organs on a twig a stage hides, organs on a mass a stage drops.
 *
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🍂️season/🧲️attachment/🟦️.ts — the real rule
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import type { Course, Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { add, cross, depthIn, extentAlong, len, mix, mul, readPlant, STAFFAGE, sub, turn, unit, world, type Scale, type Vec } from "../kit/🟦️.ts";

const [name, scaleText = "50"] = process.argv.slice(2);
const scale = Number(scaleText) as Scale;
const file = name!.endsWith(".json") ? name! : join(STAFFAGE, "🗂️catalog/🌳️vegetation", name!, "🍂️season/🔣️.json");
const season = (JSON.parse(readFileSync(file, "utf8")) as { season: Season }).season;
const plant = readPlant(season.asset);
const volume = plant.asset.volumes[`${scale}`];
const authored: readonly VolumeSolid[] = volume.status === "authored" ? volume.body : [];
const gap = (0.2 * scale) / 1000 + 0.03;
const at = (course: Course | undefined, t: number): number => {
  if (course === undefined) return 1;
  if (typeof course === "number") return course;
  const x = t * (course.length - 1);
  const i = Math.min(course.length - 2, Math.floor(x));
  return course[i]! + (course[i + 1]! - course[i]!) * (x - i);
};
function hashOf(text: string): number {
  let hash = 0x811c9dc5;
  for (let i = 0; i < text.length; i++) hash = Math.imul(hash ^ text.charCodeAt(i), 0x01000193);
  hash = Math.imul(hash ^ (hash >>> 16), 0x85ebca6b);
  hash = Math.imul(hash ^ (hash >>> 13), 0xc2b2ae35);
  return (hash ^ (hash >>> 16)) >>> 0;
}
const starts = (solid: string, prefixes: readonly string[] | undefined): boolean => prefixes === undefined || prefixes.some((p) => (p.endsWith("$") ? solid === p.slice(0, -1) : solid.startsWith(p)));
const spin = (q: readonly number[], v: Vec): Vec => {
  const u: Vec = [q[0]!, q[1]!, q[2]!];
  const t = mul(cross(u, v), 2);
  return add(add(v, mul(t, q[3]!)), cross(u, t));
};
type Cloud = { readonly points: Vec[]; readonly radii: number[] };
function cloudOf(solid: VolumeSolid): Cloud {
  const frame = plant.frames[solid.bone]!;
  const s = solid as unknown as { kind: string; radii?: Vec; sections?: { at: Vec; rx: number; ry?: number }[]; p0?: Vec; p1?: Vec; r0?: number; r1?: number; vertices?: Vec[]; triangles?: number[][]; profile?: [number, number][]; axis?: Vec; origin?: Vec; plane?: string; transform?: { translation?: Vec; rotation?: readonly number[]; scale?: Vec }; repeat?: { count: number; rotationAxis?: Vec; rotationRad?: number; origin?: Vec; translation?: Vec } };
  const local: Cloud = { points: [], radii: [] };
  const push = (p: Vec, r: number): void => { local.points.push(p); local.radii.push(r); };
  const axis = (a: Vec, b: Vec, ra: number, rb: number): void => { const n = Math.max(1, Math.ceil(len(sub(b, a)) / 0.04)); for (let i = 0; i <= n; i++) push(mix(a, b, i / n), ra + (rb - ra) * (i / n)); };
  if (s.kind === "loft") s.sections!.slice(1).forEach((section, i) => axis(s.sections![i]!.at, section.at, Math.max(s.sections![i]!.rx, s.sections![i]!.ry ?? 0), Math.max(section.rx, section.ry ?? 0)));
  else if (s.kind === "capsule") axis(s.p0!, s.p1!, s.r0!, s.r1!);
  else if (s.kind === "revolve") s.profile!.slice(1).forEach((p, i) => axis(add(s.origin!, mul(unit(s.axis!), s.profile![i]![0])), add(s.origin!, mul(unit(s.axis!), p[0])), s.profile![i]![1], p[1]));
  else if (s.kind === "ellipsoid") { const least = Math.min(...s.radii!); for (let i = 0; i < 40; i++) { const [z, phi] = [1 - (2 * (i + 0.5)) / 40, i * 2.39996]; const d: Vec = [Math.sqrt(1 - z * z) * Math.cos(phi), Math.sqrt(1 - z * z) * Math.sin(phi), z]; for (const k of [1, 0.5]) push([d[0] * (s.radii![0] - least * 0.5) * k, d[1] * (s.radii![1] - least * 0.5) * k, d[2] * (s.radii![2] - least * 0.5) * k], least * 0.5); } push([0, 0, 0], least); }
  else if (s.kind === "polyhedron") { for (const v of s.vertices!) push(v, 0.02); for (const [i, j, k] of s.triangles ?? []) { const [u, v, w] = [s.vertices![i!]!, s.vertices![j!]!, s.vertices![k!]!]; push(mul(add(add(u, v), w), 1 / 3), 0.03); push(mix(u, v, 0.5), 0.03); push(mix(v, w, 0.5), 0.03); push(mix(w, u, 0.5), 0.03); } }
  else if (s.kind === "extrude") for (const p of s.profile!) push(s.plane === "yz" ? [0, p[0], p[1]] : s.plane === "zx" ? [p[1], 0, p[0]] : [p[0], p[1], 0], 0);
  const t = s.transform;
  const placed = (p: Vec): Vec => { const k = t?.scale ?? [1, 1, 1]; const scaled: Vec = [p[0] * k[0], p[1] * k[1], p[2] * k[2]]; return add(t?.rotation ? spin(t.rotation, scaled) : scaled, t?.translation ?? [0, 0, 0]); };
  const cloud: Cloud = { points: [], radii: [] };
  for (let k = 0; k < (s.repeat?.count ?? 1); k++) local.points.forEach((p, i) => {
    let q = placed(p);
    if (s.repeat !== undefined && k > 0) { const origin = s.repeat.origin ?? [0, 0, 0]; q = add(add(origin, s.repeat.rotationAxis && s.repeat.rotationRad ? turn(sub(q, origin), unit(s.repeat.rotationAxis), s.repeat.rotationRad * k) : sub(q, origin)), mul(s.repeat.translation ?? [0, 0, 0], k)); }
    cloud.points.push(world(frame, q));
    cloud.radii.push(local.radii[i]!);
  });
  return cloud;
}

type Item = { readonly id: string; readonly owner: string; readonly organ: string; readonly cloud: Cloud; readonly ground: boolean };
const organKey = (solid: VolumeSolid): string => { const tag = (solid as { tags?: readonly string[] }).tags?.find((entry) => entry.startsWith("organ-")); return `${solid.bone}\n${tag === undefined ? solid.id.slice(solid.id.indexOf("-") + 1) : `#${tag.slice(6)}`}`; };
const item = (solid: VolumeSolid, owner: string): Item => { const cloud = cloudOf(solid); return { id: solid.id, owner, organ: `${owner}\n${organKey(solid)}`, cloud, ground: cloud.points.some((p, i) => p[1] - cloud.radii[i]! <= gap) }; };
const tissueOf = (solid: VolumeSolid): string | undefined => season.tissues.find((tissue) => tissue.materials.includes(solid.material) && starts(solid.id, tissue.ids))?.id;
const wood = authored.filter((solid) => tissueOf(solid) === undefined).map((solid) => item(solid, ""));
const leafy = authored.filter((solid) => tissueOf(solid) !== undefined).map((solid) => item(solid, `tissue ${tissueOf(solid)!}`));
const added = season.parts.flatMap((part) => part.scales[`${scale}`].body.map((solid) => item(solid, part.id)));
const all = [...wood, ...leafy, ...added];
const masses = new Map(plant.levels[scale].masses.map((mass) => [mass.id, mass]));
const CELL = 0.2;
const cells = new Map<number, number[]>();
const keyOf = (x: number, y: number, z: number): number => (x + 512) * 1048576 + (y + 512) * 1024 + (z + 512);
const sparse = (entry: Item): boolean => entry.owner.startsWith("tissue ") && masses.has(entry.id);
all.forEach((entry, index) => {
  if (sparse(entry)) return;
  entry.cloud.points.forEach((p, i) => {
    const r = entry.cloud.radii[i]! + gap;
    for (let x = Math.floor((p[0] - r) / CELL); x <= Math.floor((p[0] + r) / CELL); x++) for (let y = Math.floor((p[1] - r) / CELL); y <= Math.floor((p[1] + r) / CELL); y++) for (let z = Math.floor((p[2] - r) / CELL); z <= Math.floor((p[2] + r) / CELL); z++) {
      const key = keyOf(x, y, z);
      let list = cells.get(key);
      if (list === undefined) cells.set(key, (list = []));
      list.push(index, i);
    }
  });
});
const links: Set<number>[] = all.map(() => new Set<number>());
const deep = new Map<number, number>();
const link = (a: number, b: number): void => { links[a]!.add(b); links[b]!.add(a); };
const BIG = 1.5;
const coarse = new Map<number, number[]>();
all.forEach((entry, index) => {
  if (!sparse(entry)) return;
  const m = masses.get(entry.id)!;
  const r = Math.max(...m.radii) * 1.05;
  for (let x = Math.floor((m.centre[0] - r) / BIG); x <= Math.floor((m.centre[0] + r) / BIG); x++) for (let y = Math.floor((m.centre[1] - r) / BIG); y <= Math.floor((m.centre[1] + r) / BIG); y++) for (let z = Math.floor((m.centre[2] - r) / BIG); z <= Math.floor((m.centre[2] + r) / BIG); z++) coarse.set(keyOf(x, y, z), [...(coarse.get(keyOf(x, y, z)) ?? []), index]);
});
all.forEach((entry, index) => {
  if (sparse(entry)) return;
  entry.cloud.points.forEach((p, i) => {
    const list = cells.get(keyOf(Math.floor(p[0] / CELL), Math.floor(p[1] / CELL), Math.floor(p[2] / CELL))) ?? [];
    for (let k = 0; k < list.length; k += 2) {
      const other = list[k]!;
      if (other <= index || links[index]!.has(other)) continue;
      const q = all[other]!.cloud.points[list[k + 1]!]!;
      const reach = entry.cloud.radii[i]! + all[other]!.cloud.radii[list[k + 1]!]! + gap;
      const [dx, dy, dz] = [p[0] - q[0], p[1] - q[1], p[2] - q[2]];
      if (dx * dx + dy * dy + dz * dz <= reach * reach) link(index, other);
    }
    for (const other of coarse.get(keyOf(Math.floor(p[0] / BIG), Math.floor(p[1] / BIG), Math.floor(p[2] / BIG))) ?? []) {
      const depth = depthIn(masses.get(all[other]!.id)!, p) - (entry.cloud.radii[i]! + gap) / Math.min(...masses.get(all[other]!.id)!.radii);
      if (depth >= 1) continue;
      link(index, other);
      const key = other * 100000 + index;
      if (depth < (deep.get(key) ?? Infinity)) deep.set(key, depth);
    }
  });
});
const massIndex = all.flatMap((entry, index) => (sparse(entry) ? [index] : []));
const reachOf = (index: number, d: Vec): number => extentAlong(masses.get(all[index]!.id)!, d);
const between = (a: number, b: number): { readonly d: Vec; readonly span: number } => { const v = sub(masses.get(all[b]!.id)!.centre, masses.get(all[a]!.id)!.centre); return { d: unit(v), span: len(v) }; };
for (let i = 0; i < massIndex.length; i++) for (let j = i + 1; j < massIndex.length; j++) { const [a, b] = [massIndex[i]!, massIndex[j]!]; const { d, span } = between(a, b); if (span < reachOf(a, d) + reachOf(b, d) + gap) link(a, b); }
if (process.argv.includes("--masses")) {
  const least = all.flatMap((entry, index) => (sparse(entry) ? [Math.min(1.5, ...[...links[index]!].filter((other) => !all[other]!.owner.startsWith("tissue ") && (all[other]!.owner === "" || season.stages.every((stage) => stage.parts[all[other]!.owner] !== undefined && at(stage.parts[all[other]!.owner]!.share, 0) >= 1 && at(stage.parts[all[other]!.owner]!.share, 1) >= 1))).map((other) => deep.get(index * 100000 + other) ?? 1.5))] : [])).sort((a, b) => a - b);
  const q = (share: number): string => (least[Math.min(least.length - 1, Math.floor(share * least.length))] ?? 0).toFixed(2);
  console.log(`${season.asset}: ${least.length} masses; the size at which a mass lets go of the lasting wood: median ${q(0.5)}, 80 % ${q(0.8)}, 90 % ${q(0.9)}, 95 % ${q(0.95)}, 98 % ${q(0.98)}, most ${q(1)}; never touching: ${least.filter((d) => d >= 1).length}`);
}
const ranks = new Map<string, number>();
for (const owner of new Set(all.map((entry) => entry.owner))) {
  const organs = [...new Set(all.filter((entry) => entry.owner === owner).map((entry) => entry.organ))];
  const count = new Map<string, number>();
  for (const entry of all) if (entry.owner === owner) count.set(entry.organ, (count.get(entry.organ) ?? 0) + 1);
  const named = organs.map((organ) => ({ organ, name: count.get(organ) === 1 ? all.find((entry) => entry.organ === organ)!.id : organ.slice(organ.indexOf("\n") + 1) }));
  named.sort((a, b) => hashOf(a.name) - hashOf(b.name) || (a.name < b.name ? -1 : 1)).forEach(({ organ }, k) => ranks.set(organ, (k + 0.5) / named.length));
}
let faults = 0;
const told = new Set<string>();
for (const stage of season.stages) for (let step = 0; step <= 8; step++) {
  const t = step / 8;
  const shown = all.map((entry) => {
    if (entry.owner === "") return true;
    const look = entry.owner.startsWith("tissue ") ? stage.tissues[entry.owner.slice(7)] : stage.parts[entry.owner];
    return look !== undefined && ranks.get(entry.organ)! < at(look.share, t);
  });
  const whole = (entry: Item): boolean => { if (entry.owner === "") return true; if (!entry.owner.startsWith("tissue ")) return false; const look = stage.tissues[entry.owner.slice(7)]!; return at(look.share, t) >= 1 && at(look.size, t) === 1; };
  const reached = all.map((entry, index) => shown[index]! && (whole(entry) || entry.ground));
  const queue = reached.flatMap((yes, index) => (yes ? [index] : []));
  const sizeOf = (index: number): number => (sparse(all[index]!) ? at(stage.tissues[all[index]!.owner.slice(7)]!.size, t) : 1);
  const joined = (a: number, b: number): boolean => {
    if (sparse(all[a]!) && sparse(all[b]!)) { const { d, span } = between(a, b); return span < reachOf(a, d) * sizeOf(a) + reachOf(b, d) * sizeOf(b) + gap; }
    const [mass, other] = sparse(all[a]!) ? [a, b] : [b, a];
    return !sparse(all[mass]!) || (deep.get(mass * 100000 + other) ?? Infinity) < sizeOf(mass);
  };
  for (let k = 0; k < queue.length; k++) for (const other of links[queue[k]!]!) if (shown[other] && !reached[other] && joined(queue[k]!, other)) { reached[other] = true; queue.push(other); }
  const loose = all.filter((entry, index) => shown[index] && !reached[index]);
  if (loose.length === 0) continue;
  faults++;
  const byPart = new Map<string, string[]>();
  for (const entry of loose) byPart.set(entry.owner, [...(byPart.get(entry.owner) ?? []), entry.id]);
  const clear = (entry: Item): string => {
    let [best, who] = [Infinity, ""];
    all.forEach((other, index) => { if (other === entry || !shown[index] || !reached[index] || sparse(other)) return; for (let i = 0; i < entry.cloud.points.length; i += 3) for (let j = 0; j < other.cloud.points.length; j += 2) { const d = len(sub(entry.cloud.points[i]!, other.cloud.points[j]!)) - entry.cloud.radii[i]! - other.cloud.radii[j]!; if (d < best) [best, who] = [d, other.id]; } });
    return `${entry.id} ${(best * 100).toFixed(0)} cm from ${who}`;
  };
  const line = [...byPart].map(([part, ids]) => `${part} ${ids.length} (${process.argv.includes("--why") ? loose.filter((entry) => entry.owner === part).slice(0, 4).map(clear).join(", ") : ids.slice(0, 3).join(", ")})`).join("; ");
  if (!told.has(`${stage.stage} ${line}`)) { told.add(`${stage.stage} ${line}`); console.log(`${season.asset} ${stage.stage} ${step}/8: ${loose.length} loose: ${line}`); }
}
console.log(`${season.asset} 1:${scale}: ${faults} moments with loose solids (estimate)`);

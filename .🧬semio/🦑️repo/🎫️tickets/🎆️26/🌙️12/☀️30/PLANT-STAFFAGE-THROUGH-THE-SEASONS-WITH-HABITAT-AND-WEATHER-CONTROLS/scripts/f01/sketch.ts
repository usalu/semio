/** ✏️ Stage sketch of a season file without the engine: `node sketch.ts <asset> <season.json|-> <out.png> [stages|all] [elevation|front|plan] [progress,…] [px per metre] [x0,y0,x1,y1 metres] [scale]`.
 *
 * One tile per stage and progress: the solids of the asset and of the parts as the stage shows them (share by the hash rank of their organs, size about the pivot, material blended over the stage), painted back to front as flat silhouettes in their daylight colours with a hairline of the 1:50 texture pen. It is a fast approximation to decide sizes, counts, colours and courses between two real proofs; hidden-line removal, weather and styles are the engine's and are not imitated.
 *
 * @see ../render/proof.ts — the real sheets
 * @see ../kit/sketch.ts — the wood sketcher of the kit
 */
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";
import type { Slug, VolumeSolid } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import type { Course, Look, Season } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🍂️season/🟦️.ts";
import { add, cross, mul, readPlant, STAFFAGE, sub, turn, unit, world, type Frame, type Scale, type Vec } from "../kit/🟦️.ts";

const sharp = createRequire("/Users/ueli/Documents/semio/package.json")("sharp") as (input: Buffer | object) => { png: () => { toFile: (path: string) => Promise<unknown>; toBuffer: () => Promise<Buffer> }; composite: (layers: object[]) => ReturnType<typeof sharp> };
const [id, file, out, stagesText = "all", view = "elevation", atText = "0.5", pxText = "44", boxText = "", scaleText = "50"] = process.argv.slice(2);
const scale = Number(scaleText) as Scale;
const plant = readPlant(id!);
const season = (JSON.parse(readFileSync(file === "-" ? join(STAFFAGE, "🗂️catalog/🌳️vegetation", id!, "🍂️season/🔣️.json") : file!, "utf8")) as { season: Season }).season;
const volume = plant.asset.volumes[`${scale}`];
const authored: readonly VolumeSolid[] = volume.status === "authored" ? volume.body : [];
const hex = new Map<string, string>([...plant.asset.materials.flatMap((m) => ((m as { colour?: string }).colour ? [[m.id, (m as { colour?: string }).colour!] as [string, string]] : [])), ...Object.entries(season.colours), ...season.materials.map((m) => [m.id, m.colour ?? "#888888"] as [string, string])]);
const rgb = (colour: string): number[] => [1, 3, 5].map((i) => parseInt(colour.slice(i, i + 2), 16));
const blend = (a: string, b: string, t: number): string => `#${rgb(a).map((v, i) => Math.round(v + (rgb(b)[i]! - v) * t).toString(16).padStart(2, "0")).join("")}`;
const at = (course: Course | undefined, t: number, fallback = 1): number => {
  if (course === undefined) return fallback;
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
type Organ = { readonly name: string; readonly solids: VolumeSolid[] };
function organs(solids: readonly VolumeSolid[]): Organ[] {
  const groups = new Map<string, VolumeSolid[]>();
  for (const solid of solids) {
    const tag = (solid as { tags?: readonly string[] }).tags?.find((t) => t.startsWith("organ-"));
    const key = `${solid.bone}\n${tag === undefined ? solid.id.slice(solid.id.indexOf("-") + 1) : `#${tag.slice(6)}`}`;
    groups.set(key, [...(groups.get(key) ?? []), solid]);
  }
  return [...groups].map(([key, group]) => ({ name: group.length === 1 ? group[0]!.id : key, solids: group }));
}
function ranked(list: readonly Organ[]): Map<Organ, number> {
  const ordered = [...list].sort((a, b) => hashOf(a.name) - hashOf(b.name) || (a.name < b.name ? -1 : 1));
  return new Map(ordered.map((organ, k) => [organ, (k + 0.5) / ordered.length]));
}

const project = (p: Vec): [number, number, number] => (view === "plan" ? [p[0], -p[2], p[1]] : view === "front" ? [p[2], p[1], p[0]] : [p[0], p[1], p[2]]);
const copies = (solid: VolumeSolid): ((p: Vec) => Vec)[] => {
  const frame = plant.frames[solid.bone]!;
  const t = (solid as { transform?: { translation?: Vec; rotation?: readonly number[]; scale?: Vec } }).transform;
  const placed = (p: Vec): Vec => {
    const s = t?.scale ?? [1, 1, 1];
    const scaled: Vec = [p[0] * s[0], p[1] * s[1], p[2] * s[2]];
    return add(t?.rotation ? spin(t.rotation, scaled) : scaled, t?.translation ?? [0, 0, 0]);
  };
  const repeat = (solid as { repeat?: { count: number; rotationAxis?: Vec; rotationRad?: number; origin?: Vec; translation?: Vec } }).repeat;
  return Array.from({ length: repeat?.count ?? 1 }, (_, k) => (p: Vec): Vec => {
    let q = placed(p);
    if (repeat !== undefined && k > 0) {
      const origin = repeat.origin ?? [0, 0, 0];
      q = add(add(origin, repeat.rotationAxis && repeat.rotationRad ? turn(sub(q, origin), unit(repeat.rotationAxis), repeat.rotationRad * k) : sub(q, origin)), mul(repeat.translation ?? [0, 0, 0], k));
    }
    return world(frame, q);
  });
};
const footOf = (solid: VolumeSolid, frame: Frame): Vec => {
  const s = solid as unknown as { repeat?: { origin?: Vec }; transform?: { translation?: Vec; rotation?: readonly number[] }; sections?: { at: Vec }[]; p0?: Vec; origin?: Vec; radii?: Vec; kind: string };
  if (s.repeat?.origin) return world(frame, s.repeat.origin);
  if (s.kind === "loft") return world(frame, s.sections![0]!.at);
  if (s.kind === "capsule") return world(frame, s.p0!);
  if (s.kind === "revolve") return world(frame, s.origin!);
  if (s.kind === "ellipsoid") return world(frame, add(s.transform?.translation ?? [0, 0, 0], s.transform?.rotation ? spin(s.transform.rotation, [-s.radii![0], 0, 0]) : [-s.radii![0], 0, 0]));
  return world(frame, s.transform?.translation ?? [0, 0, 0]);
};
const hull = (points: readonly (readonly [number, number])[]): [number, number][] => {
  const sorted = [...points].sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  const turnOf = (o: readonly number[], a: readonly number[], b: readonly number[]): number => (a[0]! - o[0]!) * (b[1]! - o[1]!) - (a[1]! - o[1]!) * (b[0]! - o[0]!);
  const half = (list: readonly (readonly [number, number])[]): [number, number][] => {
    const kept: [number, number][] = [];
    for (const p of list) { while (kept.length >= 2 && turnOf(kept.at(-2)!, kept.at(-1)!, p) <= 0) kept.pop(); kept.push([p[0], p[1]]); }
    return kept.slice(0, -1);
  };
  return [...half(sorted), ...half(sorted.reverse())];
};

type Mark = { readonly depth: number; readonly points: [number, number][]; readonly fill: string; readonly round?: number };
function marksOf(solid: VolumeSolid, fill: string, size: number, pivot: Vec): Mark[] {
  const marks: Mark[] = [];
  const grow = (p: Vec): Vec => (size === 1 ? p : add(pivot, mul(sub(p, pivot), size)));
  const s = solid as unknown as { kind: string; radii?: Vec; sections?: { at: Vec; rx: number; ry?: number }[]; p0?: Vec; p1?: Vec; r0?: number; r1?: number; vertices?: Vec[]; profile?: [number, number][]; axis?: Vec; origin?: Vec; plane?: string };
  for (const copy of copies(solid)) {
    const to = (p: Vec): [number, number, number] => project(grow(copy(p)));
    const tube = (a: Vec, b: Vec, ra: number, rb: number): void => {
      const [pa, pb] = [to(a), to(b)];
      const d = [pb[0] - pa[0], pb[1] - pa[1]];
      const l = Math.hypot(d[0]!, d[1]!) || 1;
      const n = [-d[1]! / l, d[0]! / l];
      marks.push({ depth: (pa[2] + pb[2]) / 2, fill, points: [[pa[0] + n[0]! * ra * size, pa[1] + n[1]! * ra * size], [pb[0] + n[0]! * rb * size, pb[1] + n[1]! * rb * size], [pb[0] - n[0]! * rb * size, pb[1] - n[1]! * rb * size], [pa[0] - n[0]! * ra * size, pa[1] - n[1]! * ra * size]], round: Math.min(ra, rb) * size });
    };
    if (s.kind === "ellipsoid") {
      const ring: [number, number][] = [];
      let depth = 0;
      for (let i = 0; i < 14; i++) for (let j = -2; j <= 2; j++) {
        const [phi, theta] = [(i / 14) * 2 * Math.PI, (j / 2) * 1.2];
        const p = to([s.radii![0] * Math.cos(theta) * Math.cos(phi), s.radii![1] * Math.cos(theta) * Math.sin(phi), s.radii![2] * Math.sin(theta)]);
        ring.push([p[0], p[1]]);
        depth += p[2] / 70;
      }
      for (const pole of [1, -1]) { const p = to([0, 0, s.radii![2] * pole]); ring.push([p[0], p[1]]); }
      marks.push({ depth, fill, points: hull(ring) });
    } else if (s.kind === "loft") s.sections!.slice(1).forEach((section, i) => tube(s.sections![i]!.at, section.at, (s.sections![i]!.rx + (s.sections![i]!.ry ?? s.sections![i]!.rx)) / 2, (section.rx + (section.ry ?? section.rx)) / 2));
    else if (s.kind === "capsule") tube(s.p0!, s.p1!, s.r0!, s.r1!);
    else if (s.kind === "polyhedron") {
      const points = s.vertices!.map(to);
      marks.push({ depth: points.reduce((sum, p) => sum + p[2], 0) / points.length, fill, points: hull(points.map((p) => [p[0], p[1]] as const)) });
    } else if (s.kind === "extrude") {
      const lay = (p: readonly [number, number]): Vec => (s.plane === "yz" ? [0, p[0], p[1]] : s.plane === "zx" ? [p[1], 0, p[0]] : [p[0], p[1], 0]);
      const points = s.profile!.map((p) => to(lay(p)));
      marks.push({ depth: points.reduce((sum, p) => sum + p[2], 0) / points.length, fill, points: points.map((p) => [p[0], p[1]]) });
    } else if (s.kind === "revolve") {
      const axis = unit(s.axis!);
      s.profile!.slice(1).forEach((p, i) => tube(add(s.origin!, mul(axis, s.profile![i]![0])), add(s.origin!, mul(axis, p[0])), Math.max(s.profile![i]![1], 0.001), Math.max(p[1], 0.001)));
    }
  }
  return marks;
}

function stageMarks(stageId: Slug, t: number): Mark[] {
  const stage = season.stages.find((s) => s.stage === stageId);
  if (stage === undefined) throw new Error(`${id}: no stage ${stageId} (${season.stages.map((s) => s.stage).join(", ")})`);
  const marks: Mark[] = [];
  const dress = (own: string, look: Look | undefined): string => {
    const material = look?.material;
    return material === undefined ? (hex.get(own) ?? "#888888") : typeof material === "string" ? (hex.get(material) ?? "#888888") : blend(hex.get(material[0]) ?? "#888888", hex.get(material[1]) ?? "#888888", t);
  };
  const shown = (solids: readonly VolumeSolid[], look: Look | undefined, pivot: "centre" | "base"): void => {
    if (look === undefined) return;
    const [share, size] = [at(look.share, t), at(look.size, t)];
    const list = organs(solids);
    const ranks = ranked(list);
    for (const organ of list) {
      if (ranks.get(organ)! >= share) continue;
      const first = organ.solids[0]!;
      const frame = plant.frames[first.bone]!;
      const centre = (): Vec => { const points = organ.solids.flatMap((solid) => copies(solid).map((copy) => copy([0, 0, 0]))); return mul(points.reduce((sum, p) => add(sum, p), [0, 0, 0] as Vec), 1 / points.length); };
      const about = size === 1 ? ([0, 0, 0] as Vec) : pivot === "base" ? footOf(first, frame) : first.kind === "polyhedron" && organ.solids.length === 1 ? (() => { const v = (first as unknown as { vertices: Vec[] }).vertices.map(copies(first)[0]!); return mul(v.reduce((sum, p) => add(sum, p), [0, 0, 0] as Vec), 1 / v.length); })() : centre();
      for (const solid of organ.solids) marks.push(...marksOf(solid, dress(solid.material, look), size, about));
    }
  };
  const free = authored.filter((solid) => !season.tissues.some((tissue) => tissue.materials.includes(solid.material) && starts(solid.id, tissue.ids)));
  for (const solid of free) marks.push(...marksOf(solid, hex.get(solid.material) ?? "#888888", 1, [0, 0, 0]));
  for (const tissue of season.tissues) shown(authored.filter((solid) => tissue.materials.includes(solid.material) && starts(solid.id, tissue.ids)), stage.tissues[tissue.id], tissue.pivot);
  for (const part of season.parts) shown(part.scales[`${scale}`].body, stage.parts[part.id], part.pivot);
  return marks;
}

const { heightM, widthM, depthM } = plant.asset.dimensions;
const half = Math.max(widthM, depthM) * 0.56;
const box = boxText ? boxText.split(",").map(Number) : view === "plan" ? [-half, -half, half, half] : [-half, -0.4, half, heightM + 0.6];
const px = Number(pxText);
const [w, h] = [Math.round((box[2]! - box[0]!) * px), Math.round((box[3]! - box[1]!) * px)];
const pen = 0.13 * scale * 0.001 * px;
const stages = stagesText === "all" ? season.stages.map((s) => s.stage) : stagesText.split(",");
const tiles = stages.flatMap((stage) => atText.split(",").map((t) => ({ stage, t: Number(t) })));
const columns = Math.min(tiles.length, Math.max(1, Math.floor(3200 / (w + 6))));
const layers = [];
const counts: string[] = [];
for (const [i, tile] of tiles.entries()) {
  const marks = stageMarks(tile.stage, tile.t).sort((a, b) => a.depth - b.depth);
  counts.push(`${tile.stage}@${tile.t} ${marks.length}`);
  const paths = marks.map((m) => `<path d="M${m.points.map((p) => `${((p[0] - box[0]!) * px).toFixed(1)},${((box[3]! - p[1]) * px).toFixed(1)}`).join("L")}Z" fill="${m.fill}"${m.round ? ` stroke="${m.fill}" stroke-width="${(m.round * px).toFixed(2)}" stroke-linejoin="round"` : ` stroke="#2f2e28" stroke-width="${pen.toFixed(2)}"`}/>`).join("");
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h + 26}"><rect width="${w}" height="${h + 26}" fill="#f7f3e3"/>${paths}<line x1="0" x2="${w}" y1="${(box[3]! * px).toFixed(1)}" y2="${(box[3]! * px).toFixed(1)}" stroke="#55534a" stroke-width="0.6"/><text x="${w / 2}" y="${h + 19}" font-size="16" font-family="Helvetica" text-anchor="middle" fill="#001117">${tile.stage}${atText.includes(",") ? ` @${tile.t}` : ""}</text></svg>`;
  layers.push({ input: await sharp(Buffer.from(svg)).png().toBuffer(), left: (i % columns) * (w + 6), top: Math.floor(i / columns) * (h + 32) });
}
await sharp({ create: { width: columns * (w + 6), height: Math.ceil(tiles.length / columns) * (h + 32), channels: 3, background: "#ffffff" } }).composite(layers).png().toFile(out!);
console.log(out, counts.join(", "));

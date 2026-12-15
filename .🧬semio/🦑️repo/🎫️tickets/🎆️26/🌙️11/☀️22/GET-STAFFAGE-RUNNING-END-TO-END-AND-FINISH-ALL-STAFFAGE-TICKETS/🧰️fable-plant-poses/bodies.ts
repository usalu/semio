/** 🌿 Makes the drawing of a plant the projection of its body in every pose, the method of the fig tree and the honey locust: every filled flat shape (path, poly, ellipse, capsule, rect) and every filled `loft` shape (a hull drawn around several masses, which keeps its form when a pose moves them) that stands for body solids becomes a `body` shape of those solids, in each of the three views.
 * Which solids a shape stands for is read from the default pose: a solid belongs to the shape of its view that covers its projection and shares its material or thermal region (first the shape that bears the name of the solid, then: the same bone, the longer common beginning of the two names, the larger cover, the smaller shape). A solid that a `member` or a `body` shape already draws stays with it. A solid no shape of a view stands for (hidden behind the crown, left out by the author) gets a `body` shape of its own bone and material under the shapes that cover it, with the tone and material it has in another view, so that it shows as soon as a pose moves it out; it names no thermal region, so it never joins the outline of a drawn shape of that region (the depiction unites the outlines of shapes of one region on the same or neighbouring bones).
 * A shape that draws solids of several bones as one outline keeps that one outline: its solids are restated in the rest frame of the bone of the shape and carried by their own limb with skin weight 1 (`bone` the frame, `weights` the limb). A shape whose solids all hang on one other bone moves to that bone. A slender solid belongs to the unfilled stroke that follows it (the stroke of its id, else a stroke of its bone and material within 0.4 mm on paper of its outline), which becomes a `body` shape of it as the culms of the bamboo clump are drawn; a slender solid no stroke follows and no shape covers stays undrawn. Enveloping and textured solids are not drawn; repeated and already skinned solids keep their frame. A filled flat shape that is left without a solid is taken out when the drawing at rest shows the same without it: at 98 % of its face a shape painted later covers it, or the shape seen under it is no such leftover itself and has its tone and role or draws a solid of its material or thermal region, or nothing but other leftovers lies there and a solid of its material that gets a shape of its own does; a leftover that shows (a stem dot painted on the crown, a shade patch) stays as it is.
 * A body shape is filled as the shape it replaces was (a stroke a slender solid follows stays an unfilled outline); thin.ts afterwards turns the filled ones below the print feature into outlines. A flat shape left over, over solids another shape already draws, becomes a second body shape of the solids of one bone it covers.
 * Proof inside the run: every solid stands at the same place in every pose before and after (at most 0.05 mm apart), and the guard measure of every pose that is no key pose is printed per scale. Only the changed shapes, solids and decision texts are rewritten in the text of the file.
 * The measure of the file as it is comes first; a file without a failing row is left alone (exit code 3) unless `--force` is given.
 * Usage: bun bodies.ts <asset json> <out json> [--scales 50,100,200,500] [--keep <shape id>,…] [--force] [--report-only] [--rows <file: the rows of the file as it is, written on the first run and read on the next>]
 * @see ./splice.ts
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/README.md */
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { restFrames } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
import { featureOf } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts";
import { GATE, VIEWPOINTS, measureAsset, worldSolids } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import { apply, compact, elements, like, members, rewriteArray, span, type Span } from "./splice.ts";

type Json = any;
type Point = { x: number; y: number };
type View = (typeof VIEWPOINTS)[number];
type V3 = [number, number, number];

const args = process.argv.slice(2);
const flag = (name: string): string | undefined => (args.includes(name) ? args[args.indexOf(name) + 1] : undefined);
const [input, output] = args as [string, string];
const kept = new Set((flag("--keep") ?? "").split(",").filter(Boolean));
const text = readFileSync(input, "utf8");
const asset = JSON.parse(text).asset as Json;
const original = JSON.parse(text).asset as Json;
const FLAT = new Set(["path", "poly", "ellipse", "capsule", "rect", "loft"]);
const DRAWN = new Set(["member"]);
const ROLES = new Set(["body", "detail", "glazing"]);
const LOOK = ["role", "tone", "material", "penMm"] as const;
const TEXT = {
  en: (n: number, bones: string[]): string => `Frames of the body at this scale: ${n} solid(s) that the drawing shows as one outline with solids of other limbs are stated in the rest frame of the bone of that outline (${bones.join(", ")}) and each is carried by its own limb with skin weight 1, so the outline is their projection in every pose; no solid changed its place or its shape.`,
  de: (n: number, bones: string[]): string => `Rahmen des Körpers in diesem Maßstab: ${n} Körper, die die Zeichnung mit Körpern anderer Äste als einen Umriss zeigt, sind im Ruherahmen des Knochens dieses Umrisses angegeben (${bones.join(", ")}) und werden je von ihrem eigenen Ast mit Hautgewicht 1 getragen, so ist der Umriss in jeder Pose ihre Projektion; kein Körper hat seinen Ort oder seine Form geändert.`,
};

const scales = (flag("--scales") ?? "500,200,100,50").split(",").filter((d) => asset.volumes?.[d]?.status === "authored" && asset.representations[d]?.status === "authored");
const poses = (asset.poses as Json[]).filter((p) => p.key !== true).map((p) => p.id as string);
const regionMaterial = new Map<string, string>((asset.thermal?.regions ?? []).map((r: Json) => [r.id, r.material]));
const drawnAt = (a: Json, d: string, pose: string): Record<View, { shape: Json; rings: Point[][] }[]> => evaluate(a as never, { kind: "pose", pose }, { kind: "scale", scale: { denominator: Number(d) } } as never).shapes as never;

const within = (rings: readonly Point[][], x: number, y: number): boolean => {
  let odd = false;
  for (const ring of rings)
    for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) {
      const [a, b] = [ring[i]!, ring[j]!];
      if (a.y > y !== b.y > y && x < ((b.x - a.x) * (y - a.y)) / (b.y - a.y) + a.x) odd = !odd;
    }
  return odd;
};
const boxOf = (rings: readonly Point[][]): [number, number, number, number] => {
  let [x0, y0, x1, y1] = [Infinity, Infinity, -Infinity, -Infinity];
  for (const ring of rings) for (const p of ring) [x0, y0, x1, y1] = [Math.min(x0, p.x), Math.min(y0, p.y), Math.max(x1, p.x), Math.max(y1, p.y)];
  return [x0, y0, x1, y1];
};
const areaOf = (rings: readonly Point[][]): number => Math.abs(rings.reduce((sum, ring) => sum + Math.abs(ring.reduce((s, p, i) => s + p.x * ring[(i + 1) % ring.length]!.y - ring[(i + 1) % ring.length]!.x * p.y, 0)) / 2, 0));
type Mask = { box: [number, number, number, number]; n: number; bits: Uint8Array };
/** 🏁 The even-odd filling of rings as a raster of 256 by 256 cells over their box, for many point tests. */
const maskOf = (rings: readonly Point[][]): Mask => {
  const n = 256;
  const box = boxOf(rings);
  const bits = new Uint8Array(n * n);
  const [w, h] = [(box[2] - box[0]) / n || 1e-12, (box[3] - box[1]) / n || 1e-12];
  for (let j = 0; j < n; j++) {
    const y = box[1] + (j + 0.5) * h;
    const xs: number[] = [];
    for (const ring of rings)
      for (let i = 0, k = ring.length - 1; i < ring.length; k = i++) {
        const [a, b] = [ring[i]!, ring[k]!];
        if (a.y > y !== b.y > y) xs.push(((b.x - a.x) * (y - a.y)) / (b.y - a.y) + a.x);
      }
    xs.sort((a, b) => a - b);
    for (let k = 0; k + 1 < xs.length; k += 2) {
      const [from, to] = [Math.max(0, Math.ceil((xs[k]! - box[0]) / w - 0.5)), Math.min(n - 1, Math.floor((xs[k + 1]! - box[0]) / w - 0.5))];
      for (let i = from; i <= to; i++) bits[j * n + i] = 1;
    }
  }
  return { box, n, bits };
};
const masked = (mask: Mask, x: number, y: number): boolean => {
  const [i, j] = [Math.floor(((x - mask.box[0]) / (mask.box[2] - mask.box[0] || 1e-12)) * mask.n), Math.floor(((y - mask.box[1]) / (mask.box[3] - mask.box[1] || 1e-12)) * mask.n)];
  return i >= 0 && j >= 0 && i < mask.n && j < mask.n && mask.bits[j * mask.n + i] === 1;
};
const offLines = (p: Point, lines: readonly Point[][]): number => {
  let best = Infinity;
  for (const line of lines)
    for (let i = 0; i + 1 < line.length; i++) {
      const [a, b] = [line[i]!, line[i + 1]!];
      const [ux, uy] = [b.x - a.x, b.y - a.y];
      const t = Math.max(0, Math.min(1, ((p.x - a.x) * ux + (p.y - a.y) * uy) / (ux * ux + uy * uy || 1)));
      best = Math.min(best, Math.hypot(a.x + t * ux - p.x, a.y + t * uy - p.y));
    }
  return best;
};
const FEATURE_MM = 0.2;
const widthOf = (rings: readonly Point[][]): number => {
  const around = rings.reduce((sum, ring) => sum + ring.reduce((s, p, i) => s + Math.hypot(ring[(i + 1) % ring.length]!.x - p.x, ring[(i + 1) % ring.length]!.y - p.y), 0), 0);
  return around > 0 ? (2 * areaOf(rings)) / around : 0;
};
const kinOf = (a: string, b: string): number => {
  const [x, y] = [a.split("-"), b.split("-")];
  let n = 0;
  while (n < x.length && n < y.length && x[n] === y[n]) n++;
  return n;
};
const samplesOf = (rings: readonly Point[][]): Point[] => {
  const [x0, y0, x1, y1] = boxOf(rings);
  for (const n of [24, 48, 96, 192]) {
    const out: Point[] = [];
    for (let i = 0; i < n; i++)
      for (let j = 0; j < n; j++) {
        const [x, y] = [x0 + ((i + 0.5) / n) * (x1 - x0), y0 + ((j + 0.5) / n) * (y1 - y0)];
        if (within(rings, x, y)) out.push({ x, y });
      }
    if (out.length >= 40) return out;
  }
  return rings.flat();
};

const quatOf = (m: number[][]): [number, number, number, number] => {
  const trace = m[0]![0]! + m[1]![1]! + m[2]![2]!;
  let q: [number, number, number, number];
  if (trace > 0) {
    const s = Math.sqrt(trace + 1) * 2;
    q = [(m[2]![1]! - m[1]![2]!) / s, (m[0]![2]! - m[2]![0]!) / s, (m[1]![0]! - m[0]![1]!) / s, s / 4];
  } else if (m[0]![0]! > m[1]![1]! && m[0]![0]! > m[2]![2]!) {
    const s = Math.sqrt(1 + m[0]![0]! - m[1]![1]! - m[2]![2]!) * 2;
    q = [s / 4, (m[0]![1]! + m[1]![0]!) / s, (m[0]![2]! + m[2]![0]!) / s, (m[2]![1]! - m[1]![2]!) / s];
  } else if (m[1]![1]! > m[2]![2]!) {
    const s = Math.sqrt(1 + m[1]![1]! - m[0]![0]! - m[2]![2]!) * 2;
    q = [(m[0]![1]! + m[1]![0]!) / s, s / 4, (m[1]![2]! + m[2]![1]!) / s, (m[0]![2]! - m[2]![0]!) / s];
  } else {
    const s = Math.sqrt(1 + m[2]![2]! - m[0]![0]! - m[1]![1]!) * 2;
    q = [(m[0]![2]! + m[2]![0]!) / s, (m[1]![2]! + m[2]![1]!) / s, s / 4, (m[1]![0]! - m[0]![1]!) / s];
  }
  return q;
};
const quatTimes = (a: number[], b: number[]): [number, number, number, number] => [a[3]! * b[0]! + a[0]! * b[3]! + a[1]! * b[2]! - a[2]! * b[1]!, a[3]! * b[1]! - a[0]! * b[2]! + a[1]! * b[3]! + a[2]! * b[0]!, a[3]! * b[2]! + a[0]! * b[1]! - a[1]! * b[0]! + a[2]! * b[3]!, a[3]! * b[3]! - a[0]! * b[0]! - a[1]! * b[1]! - a[2]! * b[2]!];
const round = (x: number, digits: number): number => Number(x.toFixed(digits)) + 0;
const rest = Object.fromEntries(Object.entries(restFrames(asset.rig)).map(([id, solved]) => [id, (solved as Json).frame as { o: V3; u: V3; v: V3; w: V3 }]));
const dot = (a: V3, b: V3): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];

/** 🦴 A solid of the limb `solid.bone` restated in the rest frame of `home` and carried by its limb. */
function rehome(solid: Json, home: string): void {
  const [from, to] = [rest[solid.bone]!, rest[home]!];
  const axes = (f: typeof from): V3[] => [f.u, f.v, f.w];
  const m = axes(to).map((a) => axes(from).map((b) => dot(a, b)));
  const offset: V3 = [from.o[0] - to.o[0], from.o[1] - to.o[1], from.o[2] - to.o[2]];
  const old = solid.transform ?? {};
  const t = (old.translation ?? [0, 0, 0]) as V3;
  const translation = axes(to).map((a, i) => round(m[i]![0]! * t[0] + m[i]![1]! * t[1] + m[i]![2]! * t[2] + dot(a, offset), 7));
  let rotation = quatTimes(quatOf(m), old.rotation ?? [0, 0, 0, 1]);
  const length = Math.hypot(...rotation);
  rotation = rotation.map((x) => round((x / length) * (rotation[3] < 0 ? -1 : 1), 10)) as never;
  solid.weights = [{ bone: solid.bone, weight: 1 }];
  solid.bone = home;
  solid.transform = { ...(old.scale === undefined ? {} : { scale: old.scale }), rotation, translation };
}

const dims = [asset.dimensions.widthM, asset.dimensions.heightM, asset.dimensions.depthM];
/** 📏 The guard measure of every pose that is no key pose at every scale, one printed row each; the number of failing rows. */
function measure(a: Json, label: string, keep?: string): number {
  let failed = 0;
  const lines: string[] = [];
  for (const d of scales) {
    const feature = featureOf(Number(d) as never);
    for (const pose of poses) {
      const m = measureAsset(a as never, Number(d), pose, undefined, feature);
      const boxOk = pose !== a.presentation.defaultPose || m.bbox.every((b, k) => Math.abs(b - dims[k]!) <= feature);
      const rows = VIEWPOINTS.map((v) => ({ v, iou: m.views[v].iou, h: m.views[v].hausdorffM, ok: m.views[v].iou >= GATE.iou && m.views[v].hausdorffM <= 2 * feature }));
      const ok = boxOk && rows.every((r) => r.ok);
      if (!ok) failed++;
      lines.push(`${label} ${a.id} 1:${d} ${pose} ${boxOk ? "" : "BBOX "}| ${rows.map((r) => `${r.v} iou ${r.iou.toFixed(3)} h ${r.h.toFixed(4)}${r.ok ? "" : " MISS"}`).join(" | ")} ${ok ? "PASS" : "FAIL"}`);
      console.log(lines.at(-1));
    }
  }
  if (keep !== undefined) writeFileSync(keep, `${lines.join("\n")}\n`);
  return failed;
}
const clock = Date.now();
const rowsFile = flag("--rows");
const known = rowsFile !== undefined && existsSync(rowsFile) ? readFileSync(rowsFile, "utf8") : undefined;
if (known !== undefined) process.stdout.write(known);
const failedBefore = known !== undefined ? known.split("\n").filter((row) => row.endsWith("FAIL")).length : measure(original, "BEFORE", rowsFile);
console.log(`measured in ${((Date.now() - clock) / 1000).toFixed(0)} s`);
console.log(`${asset.id}: ${failedBefore} of ${scales.length * poses.length} row(s) fail before`);
if (failedBefore === 0 && !args.includes("--force")) process.exit(3);

const edits: (Span & { text: string })[] = [];
const root = span(text, 0, ["asset"]).start;
const log: string[] = [];

for (const d of scales) {
  const body = asset.volumes[d].body as Json[];
  const geometry = asset.representations[d].geometry as Record<View, Json[]>;
  const regionsOf = new Map<string, Set<string>>();
  for (const entry of asset.volumes[d].thermal ?? []) if (typeof entry.of === "string" && entry.region !== undefined) regionsOf.set(entry.of, (regionsOf.get(entry.of) ?? new Set()).add(entry.region));
  const free = (s: Json): boolean => s.envelope !== true && s.texture !== true;
  const movable = (s: Json): boolean => s.weights === undefined && s.repeat === undefined && s.sectionFaces === undefined;
  const matchOf = (shape: Json, solid: Json): number => {
    const regions = [shape.region, ...(shape.regions ?? [])].filter((x) => x !== undefined) as string[];
    const stated = new Set<string | undefined>([shape.material, ...regions.map((r) => regionMaterial.get(r))].filter((x) => x !== undefined));
    return stated.has(solid.material) || regions.some((r) => regionsOf.get(solid.id)?.has(r)) ? 2 : stated.size === 0 && regions.length === 0 ? 1 : 0;
  };
  const probe: Json = structuredClone(asset);
  for (const view of VIEWPOINTS) (probe.representations[d].geometry[view] as Json[]).push(...body.filter(free).map((s) => ({ kind: "body", id: `probe--${s.id}`, bone: s.bone, role: "detail", z: 0, filled: true, tone: 0.5, of: [s.id] })));
  const drawn = drawnAt(probe, d, asset.presentation.defaultPose);
  type Use = { shape: Json; at: number; solids: Json[]; widthM: number };
  const representation = asset.representations[d];
  const uses: Record<View, Use[]> = { elevation: [], front: [], plan: [] };
  const gone: Record<View, Set<number>> = { elevation: new Set(), front: new Set(), plan: new Set() };
  const under: Record<View, { solid: Json; z: number | undefined; before: number }[]> = { elevation: [], front: [], plan: [] };
  for (const view of VIEWPOINTS) {
    const shapes = geometry[view];
    const items = drawn[view];
    const ringsOf = new Map(items.map((item) => [item.shape.id as string, item.rings.filter((r) => r.length >= 3)]));
    if (new Set(shapes.map((s) => s.id)).size !== shapes.length) throw new Error(`1:${d} ${view}: two shapes share an id`);
    const cands = shapes.map((shape, at) => ({ shape, at, rings: ringsOf.get(shape.id) ?? [] })).filter((c) => (FLAT.has(c.shape.kind) || DRAWN.has(c.shape.kind)) && ROLES.has(c.shape.role) && c.shape.filled === true && c.shape.cut !== true && c.shape.groundProjection !== true && !kept.has(c.shape.id) && c.rings.length > 0).map((c) => ({ ...c, box: boxOf(c.rings), area: areaOf(c.rings), drawn: DRAWN.has(c.shape.kind), mask: maskOf(c.rings) }));
    const linesOf = new Map(items.map((item) => [item.shape.id as string, item.rings.filter((r) => r.length >= 2)]));
    const strokes = shapes.map((shape, at) => ({ shape, at, lines: linesOf.get(shape.id) ?? [] })).filter((c) => FLAT.has(c.shape.kind) && ROLES.has(c.shape.role) && c.shape.filled !== true && c.shape.cut !== true && c.shape.groundProjection !== true && !kept.has(c.shape.id) && c.lines.length > 0);
    const named = new Set<string>(shapes.filter((s) => s.kind === "body").flatMap((s) => s.of as string[]));
    const unfollowed: string[] = [];
    const byShape = new Map<number, Json[]>();
    const bare: string[] = [];
    const also = new Map<number, Json[]>();
    const solidBox = new Map<string, [number, number, number, number]>();
    const solidRings = new Map<string, Point[][]>();
    const solidMask = new Map<string, Mask>();
    for (const solid of body.filter((s) => free(s) && !named.has(s.id))) {
      const rings = ringsOf.get(`probe--${solid.id}`) ?? [];
      if (rings.length === 0) continue;
      const samples = samplesOf(rings);
      const [x0, y0, x1, y1] = boxOf(rings);
      solidBox.set(solid.id, [x0, y0, x1, y1]);
      solidRings.set(solid.id, rings);
      if (solid.slender === true) {
        const corners = rings.flat();
        const follows = strokes.filter((c) => c.shape.id === solid.id || (c.shape.bone === solid.bone && matchOf(c.shape, solid) > 0)).map((c) => ({ c, apart: c.shape.id === solid.id ? -1 : corners.reduce((sum, p) => sum + offLines(p, c.lines), 0) / corners.length })).filter((f) => f.apart <= 0.0004 * Number(d)).sort((a, b) => a.apart - b.apart)[0];
        if (follows !== undefined) {
          byShape.set(follows.c.at, [...(byShape.get(follows.c.at) ?? []), solid]);
          continue;
        }
      }
      const rated = cands.filter((c) => c.box[0] <= x1 && c.box[2] >= x0 && c.box[1] <= y1 && c.box[3] >= y0).map((c) => ({ ...c, cover: samples.filter((p) => masked(c.mask, p.x, p.y)).length / samples.length, match: matchOf(c.shape, solid), own: Number(c.shape.id === solid.id) * 2 + Number(solid.id.startsWith(`${c.shape.id}-`) || c.shape.id.startsWith(`${solid.id}-`)), kin: kinOf(c.shape.id, solid.id) })).filter((c) => c.cover >= 0.5 || c.own > 0);
      const best = rated.filter((c) => c.match > 0).sort((a, b) => b.own - a.own || b.match - a.match || Number(b.shape.bone === solid.bone) - Number(a.shape.bone === solid.bone) || b.kin - a.kin || Number(b.cover >= 0.8) - Number(a.cover >= 0.8) || Math.round(b.cover * 20) - Math.round(a.cover * 20) || a.area - b.area || b.shape.z - a.shape.z)[0];
      for (const c of rated) if (c.match > 0 && !c.drawn && c !== best && (c.cover >= 0.5 || c.own > 0)) also.set(c.at, [...(also.get(c.at) ?? []), solid]);
      if (best?.drawn === true) continue;
      if (best !== undefined) byShape.set(best.at, [...(byShape.get(best.at) ?? []), solid]);
      else if (solid.slender === true && rated.length === 0) unfollowed.push(solid.id);
      else under[view].push({ solid, z: rated.length === 0 ? (bare.push(solid.id), undefined) : Math.min(...rated.map((c) => c.shape.z)), before: rated.length === 0 ? shapes.length : Math.min(...rated.map((c) => c.at)) });
    }
    const loose = cands.filter((c) => !c.drawn && !byShape.has(c.at)).flatMap((c) => under[view].filter((u) => matchOf(c.shape, u.solid) === 2).map((u) => {
      const b = solidBox.get(u.solid.id)!;
      const reach = Math.max(Math.hypot(c.box[2] - c.box[0], c.box[3] - c.box[1]), Math.hypot(b[2] - b[0], b[3] - b[1]));
      return { c, u, apart: Math.hypot((c.box[0] + c.box[2] - b[0] - b[2]) / 2, (c.box[1] + c.box[3] - b[1] - b[3]) / 2), reach };
    })).filter((pair) => pair.apart <= 2 * pair.reach).sort((a, b) => a.apart - b.apart);
    if (unfollowed.length > 0) log.push(`1:${d} ${view}: ${unfollowed.length} slender solid(s) stay undrawn, no stroke follows them and no shape covers them: ${unfollowed.slice(0, 12).join(", ")}${unfollowed.length > 12 ? ", …" : ""}`);
    if (bare.length > 0) log.push(`1:${d} ${view}: ${bare.length} solid(s) lie under no filled shape: ${bare.slice(0, 12).join(", ")}${bare.length > 12 ? ", …" : ""}`);
    let [marks, farthest] = [0, 0];
    for (const { c, u, apart } of loose) {
      if (byShape.has(c.at) || !under[view].includes(u)) continue;
      byShape.set(c.at, [u.solid]);
      under[view].splice(under[view].indexOf(u), 1);
      [marks, farthest] = [marks + 1, Math.max(farthest, apart)];
    }
    if (marks > 0) log.push(`1:${d} ${view}: ${marks} mark(s) beside their solid take the nearest solid of their material that no shape stood for, at most ${(farthest * 1000).toFixed(0)} mm away`);
    for (const [at, solids] of byShape) uses[view].push({ shape: shapes[at]!, at, solids, widthM: Math.min(...solids.map((solid) => widthOf(solidRings.get(solid.id)!))) });
    const idle: string[] = [];
    const again: string[] = [];
    const fills = shapes.map((shape, at) => ({ shape, at, rings: ringsOf.get(shape.id) ?? [] })).filter((f) => f.shape.filled === true && f.rings.length > 0).map((f) => {
      const masks = byShape.has(f.at) ? byShape.get(f.at)!.map((s) => solidMask.get(s.id) ?? solidMask.set(s.id, maskOf(solidRings.get(s.id)!)).get(s.id)!) : [maskOf(f.rings)];
      return { ...f, masks, box: masks.reduce((b, m) => [Math.min(b[0]!, m.box[0]), Math.min(b[1]!, m.box[1]), Math.max(b[2]!, m.box[2]), Math.max(b[3]!, m.box[3])], [Infinity, Infinity, -Infinity, -Infinity]) };
    }).sort((a, b) => b.shape.z - a.shape.z || b.at - a.at);
    const spare = cands.filter((x) => !x.drawn && !byShape.has(x.at));
    const spareAt = new Set(spare.map((c) => c.at));
    for (const c of spare) {
      const samples = samplesOf(c.rings);
      const below = under[view].filter((u) => matchOf(c.shape, u.solid) === 2).map((u) => solidMask.get(u.solid.id) ?? solidMask.set(u.solid.id, maskOf(solidRings.get(u.solid.id)!)).get(u.solid.id)!);
      const same = samples.filter((p) => {
        const top = fills.find((f) => !spareAt.has(f.at) && f.box[0]! <= p.x && f.box[2]! >= p.x && f.box[1]! <= p.y && f.box[3]! >= p.y && f.masks.some((mask) => masked(mask, p.x, p.y)));
        if (top === undefined) return below.some((mask) => masked(mask, p.x, p.y));
        return (top.shape.z > c.shape.z || (top.shape.z === c.shape.z && top.at > c.at) || ((top.shape.tone === c.shape.tone && top.shape.role === c.shape.role) || (byShape.get(top.at) ?? []).some((solid) => matchOf(c.shape, solid) === 2)));
      }).length;
      if (same >= 0.98 * samples.length) {
        gone[view].add(c.at);
        continue;
      }
      const shown = also.get(c.at) ?? [];
      const bones = new Map<string, number>();
      for (const solid of shown) bones.set(solid.bone, (bones.get(solid.bone) ?? 0) + 1);
      const bone = bones.has(c.shape.bone) ? c.shape.bone : [...bones].sort((a, b) => b[1] - a[1])[0]?.[0];
      const solids = shown.filter((solid) => solid.bone === bone);
      if (solids.length === 0) idle.push(c.shape.id);
      else {
        uses[view].push({ shape: c.shape, at: c.at, solids, widthM: Math.min(...solids.map((solid) => widthOf(solidRings.get(solid.id)!))) });
        again.push(c.shape.id);
      }
    }
    if (again.length > 0) log.push(`1:${d} ${view}: ${again.length} flat shape(s) over solids another shape already draws become a second body shape of the solids of one bone they cover: ${again.slice(0, 12).join(", ")}${again.length > 12 ? ", …" : ""}`);
    if (gone[view].size > 0) log.push(`1:${d} ${view}: ${gone[view].size} flat shape(s) left out, the drawing shows the same without them (a shape painted later covers them, or the shape under them has their tone or draws their material): ${[...gone[view]].map((at) => shapes[at]!.id).join(", ")}`);
    if (idle.length > 0) log.push(`1:${d} ${view}: ${idle.length} flat shape(s) stay, no solid is theirs: ${idle.slice(0, 12).join(", ")}${idle.length > 12 ? ", …" : ""}`);
  }
  const home = new Map<string, string>();
  const spanning = VIEWPOINTS.flatMap((view) => uses[view]).filter((use) => new Set(use.solids.map((s) => s.bone)).size > 1).sort((a, b) => b.solids.length - a.solids.length);
  for (const use of spanning) for (const solid of use.solids) if (!home.has(solid.id)) home.set(solid.id, movable(solid) ? use.shape.bone : solid.bone);
  const moved = body.filter((s) => home.has(s.id) && home.get(s.id) !== s.bone);
  const limb = new Map<string, string>(moved.map((s) => [s.id, s.bone]));
  for (const solid of moved) rehome(solid, home.get(solid.id)!);
  const order = new Map<string, number>(body.map((s, i) => [s.id, i]));
  const names = (solids: Json[]): string[] => solids.map((s) => s.id as string).sort((a, b) => order.get(a)! - order.get(b)!);
  const lookOf = new Map<string, Json>();
  for (const view of VIEWPOINTS) for (const use of uses[view]) for (const solid of use.solids) if (!lookOf.has(solid.id)) lookOf.set(solid.id, use.shape);
  let [turned, added, split] = [0, 0, 0];
  for (const view of VIEWPOINTS) {
    const shapes = geometry[view];
    const taken = new Set(shapes.map((s) => s.id as string));
    const fresh = (id: string): string => {
      let name = id;
      for (let k = 2; taken.has(name); k++) name = `${id}-${k}`;
      taken.add(name);
      return name;
    };
    const next: { at: number; rank: number; shape: Json; changed: boolean }[] = shapes.map((shape, at) => ({ at, rank: 1, shape, changed: false }));
    for (const use of uses[view]) {
      const groups = new Map<string, Json[]>();
      for (const solid of use.solids) groups.set(solid.bone, [...(groups.get(solid.bone) ?? []), solid]);
      const own = groups.has(use.shape.bone) ? use.shape.bone : [...groups].sort((a, b) => b[1].length - a[1].length)[0]![0];
      const base: Json = Object.fromEntries(["id", "bone", "role", "z", "filled", "tone", "region", "regions", "material", "hatch", "penMm"].filter((k) => use.shape[k] !== undefined).map((k) => [k, use.shape[k]]));
      next[use.at] = { at: use.at, rank: 1, changed: true, shape: { ...base, bone: own, kind: "body", of: names(groups.get(own)!) } };
      turned++;
      for (const [bone, solids] of groups) {
        if (bone === own) continue;
        next.push({ at: use.at, rank: 2, changed: true, shape: { ...base, id: fresh(`${use.shape.id}-${bone}`), bone, kind: "body", of: names(solids) } });
        split++;
      }
    }
    const hidden = new Map<string, { solids: Json[]; z: number | undefined; before: number }>();
    for (const { solid, z, before } of under[view]) {
      const key = `${solid.bone} ${solid.material} ${solid.role} ${solid.tone}`;
      const group = hidden.get(key) ?? { solids: [], z: undefined, before: shapes.length };
      hidden.set(key, { solids: [...group.solids, solid], z: z === undefined ? group.z : Math.min(z, group.z ?? Infinity), before: Math.min(before, group.before) });
    }
    for (const { solids, z, before } of hidden.values()) {
      const first = solids[0]!;
      const twin = solids.map((s) => lookOf.get(s.id)).find((s) => s !== undefined);
      const look: Json = twin === undefined ? { role: first.role, tone: first.tone, material: first.material } : Object.fromEntries(LOOK.filter((k) => twin[k] !== undefined).map((k) => [k, twin[k]]));
      const { role: stated, ...others } = look;
      const role = look.penMm !== undefined || representation.pens?.[stated] != null ? stated : "body";
      next.push({ at: before, rank: 0, changed: true, shape: { id: fresh(`${first.bone}-${first.material}`), bone: first.bone, role, z: round(z === undefined ? (twin?.z ?? 1) : z - 0.001, 6), filled: true, ...others, kind: "body", of: names(solids) } });
      added++;
    }
    next.sort((a, b) => a.at - b.at || a.rank - b.rank);
    for (let i = next.length - 1; i >= 0; i--) if (next[i]!.rank === 1 && gone[view].has(next[i]!.at)) next.splice(i, 1);
    if (next.some((n) => n.changed) || gone[view].size > 0) {
      const array = span(text, root, ["representations", d, "geometry", view]);
      const old = elements(text, array.start);
      edits.push({ ...array, text: rewriteArray(text, array, next.map((n) => (n.changed ? { value: n.shape } : old[n.at]!))) });
    }
    geometry[view] = next.map((n) => n.shape);
  }
  if (moved.length > 0) {
    const array = span(text, root, ["volumes", d, "body"]);
    const old = elements(text, array.start);
    for (const solid of moved) {
      const at = old[order.get(solid.id)!]!;
      const parts = members(text, at.start);
      const boneAt = parts.find((m) => m.key === "bone")!;
      const transformAt = parts.find((m) => m.key === "transform");
      const spaced = /": /.test(text.slice(at.start, at.end));
      const lead = `,${text.slice(parts[0]!.end + 1, parts[1]!.keyStart)}`;
      const member = (key: string, value: unknown): string => `${lead}${JSON.stringify(key)}${spaced ? ": " : ":"}${compact(value, spaced)}`;
      edits.push({ ...boneAt, text: `${JSON.stringify(solid.bone)}${member("weights", solid.weights)}${transformAt === undefined ? member("transform", solid.transform) : ""}` });
      if (transformAt !== undefined) edits.push({ ...transformAt, text: like(text, transformAt, solid.transform) });
    }
    const note = { en: TEXT.en(moved.length, [...new Set(moved.map((s) => s.bone as string))]), de: TEXT.de(moved.length, [...new Set(moved.map((s) => s.bone as string))]) };
    const decisions = span(text, root, ["volumes", d, "decisions"]);
    const olds = elements(text, decisions.start);
    edits.push({ ...decisions, text: rewriteArray(text, decisions, [...olds, { value: note }]) });
    asset.volumes[d].decisions.push(note);
  }
  log.push(`1:${d}: done ${((Date.now() - clock) / 1000).toFixed(0)} s after the start`);
  log.push(`1:${d}: ${turned} shape(s) turned into body shapes, ${split} split by bone, ${added} added for solids no shape stood for, ${moved.length} solid(s) restated in the frame of ${[...new Set(moved.map((s) => s.bone))].join(", ") || "-"} (limbs: ${[...new Set(limb.values())].length})`);
}

let worst = 0;
for (const d of scales)
  for (const pose of poses) {
    const place = (a: Json): Map<string, Float64Array> => new Map(worldSolids(a as never, evaluate(a as never, { kind: "pose", pose }, { kind: "scale", scale: { denominator: Number(d) } } as never).bones as never, Number(d)).map((w) => [w.id, w.positions]));
    const [was, now] = [place(original), place(asset)];
    for (const [id, positions] of was) for (let i = 0; i < positions.length; i++) worst = Math.max(worst, Math.abs(positions[i]! - now.get(id)![i]!));
  }
log.push(`solids: at most ${(worst * 1000).toFixed(4)} mm from their place before, over ${poses.length} pose(s) and ${scales.length} scale(s)`);
if (worst > 5e-5) throw new Error(`a solid moved by ${worst} m`);

const failed = measure(asset, "AFTER");
for (const line of log) console.log(line);
const out = apply(text, edits);
const same = (a: Json, b: Json): boolean => a === b || (typeof a === "object" && typeof b === "object" && a !== null && b !== null && Array.isArray(a) === Array.isArray(b) && Object.keys(a).length === Object.keys(b).length && Object.keys(a).every((k) => same(a[k], b[k])));
if (!same(JSON.parse(out).asset, asset)) {
  const [a, b] = [JSON.parse(out).asset, asset];
  for (const d of scales) for (const key of ["body", "decisions"]) if (!same(a.volumes[d][key], b.volumes[d][key])) console.log(`text differs from the model at volumes ${d} ${key}`);
  for (const d of scales) for (const view of VIEWPOINTS) if (!same(a.representations[d].geometry[view], b.representations[d].geometry[view])) console.log(`text differs from the model at representations ${d} ${view}`);
  throw new Error("the rewritten text is not the rewritten asset");
}
console.log(`${asset.id}: ${failed} failing row(s), ${edits.length} value(s) rewritten${args.includes("--report-only") ? ", nothing written" : ""}`);
if (!args.includes("--report-only")) writeFileSync(output, out);
process.exit(failed === 0 ? 0 : 1);

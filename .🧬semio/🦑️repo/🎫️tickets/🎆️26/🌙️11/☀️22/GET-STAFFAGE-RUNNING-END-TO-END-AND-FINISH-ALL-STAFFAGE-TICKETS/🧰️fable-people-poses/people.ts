/** 🧍 Makes the drawing of a person follow the posed body: a filled flat shape (path, poly, ellipse, capsule, rect) that stands for body solids and leaves them in a pose becomes a `body` shape of those solids, in each of the three views. It is `bodies.ts` of lane fable-plant-poses (the same reading of which solids a shape stands for, the same restating of solids of several bones in the frame of their one outline, the same proof that no solid moved) with a choice of shapes, because the drawing of a person typifies thin parts for print and must keep those that already follow.
 * Only scales with a failing row are touched (`--all-scales`: every scale). Per scale every shape is marked by how much farther it lies from its solids in a pose than in the default pose, or by how far beyond one smallest feature it lies from them in any pose, whichever is more (the larger of the two one-sided distances between the outline of the shape and the united outlines of its solids, over every pose that is no key pose, per view). The fewest shapes in the order of that mark are turned with which every row of the scale passes (found by halving, every trial measured with the guard), each with the other shapes of its solids in the other views, so that the three views stay one body; a solid no shape stood for that a turned shape covered is drawn under its covers. When turning every shape with a solid leaves a failing row, every solid no shape stood for is drawn and leftover flat shapes are taken out as well, as the plant tool does.
 * A `loft` shape is read like a flat shape (its sections are a second statement of the body and leave the solids where those are carried by other bones); a `member` keeps its solids. A filled flat shape that no solid is assigned to (a fill between parts) stands for the solids of its bone that it covers by half or more, together with the shapes that draw them.
 * A mark that lies beside every solid (a knee patch, a seam) stays the flat shape it is; `--marks` gives it the nearest solid of its material that no shape stood for, as the plant tool does.
 * The measure of the file as it is comes first; a file without a failing row is left alone (exit code 3) unless `--force` is given. Only the changed shapes, solids and decision texts are rewritten in the text of the file.
 * Usage: bun people.ts <asset json> <out json> [--scales 50,100,200,500] [--all-scales] [--keep <shape id>,…] [--marks] [--force] [--report-only]
 * @see ../🧰️fable-plant-poses/bodies.ts
 * @see ../🧰️fable-plant-poses/splice.ts
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/README.md */
import { readFileSync, writeFileSync } from "node:fs";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { restFrames } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🦴️rig/🟦️.ts";
import { featureOf } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🧱️rules/🟦️.ts";
import { GATE, VIEWPOINTS, measureAsset, worldSolids } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🌓️silhouette/🟦️.ts";
import { validateRanges } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🟦️.ts";
import { DEFAULT_PRINT_PROFILE, measureSuitability } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🖨️representation/🟦️.ts";
import { checkVolumes } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🧊️volumes/🟦️.ts";
import { apply, compact, elements, like, members, rewriteArray, span, type Span } from "../🧰️fable-plant-poses/splice.ts";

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
const FLAT = new Set(["path", "poly", "ellipse", "capsule", "rect"]);
const DRAWN = new Set(["member", "loft"]);
const ROLES = new Set(["body", "detail", "glazing"]);
const LOOK = ["role", "tone", "material", "penMm"] as const;
const TEXT = {
  en: (n: number, bones: string[]): string => `Frames of the body at this scale: ${n} solid(s) that the drawing shows as one outline with solids of other limbs are stated in the rest frame of the bone of that outline (${bones.join(", ")}) and each is carried by its own limb with skin weight 1, so the outline is their projection in every pose; no solid changed its place or its shape.`,
  de: (n: number, bones: string[]): string => `Rahmen des Körpers in diesem Maßstab: ${n} Körper, die die Zeichnung mit Körpern anderer Glieder als einen Umriss zeigt, sind im Ruherahmen des Knochens dieses Umrisses angegeben (${bones.join(", ")}) und werden je von ihrem eigenen Glied mit Hautgewicht 1 getragen, so ist der Umriss in jeder Pose ihre Projektion; kein Körper hat seinen Ort oder seine Form geändert.`,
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
function measure(a: Json, label: string | undefined, only: readonly string[] = scales, missed?: Set<string>, views?: string[]): number {
  let failed = 0;
  for (const d of only) {
    const feature = featureOf(Number(d) as never);
    for (const pose of poses) {
      const m = measureAsset(a as never, Number(d), pose, undefined, feature);
      const boxOk = pose !== a.presentation.defaultPose || m.bbox.every((b, k) => Math.abs(b - dims[k]!) <= feature);
      const rows = VIEWPOINTS.map((v) => ({ v, iou: m.views[v].iou, h: m.views[v].hausdorffM, ok: m.views[v].iou >= GATE.iou && m.views[v].hausdorffM <= 2 * feature }));
      const ok = boxOk && rows.every((r) => r.ok);
      if (!ok) failed++;
      if (!ok) missed?.add(d);
      for (const r of rows) if (!r.ok) views?.push(`${d} ${pose} ${r.v}`);
      if (label !== undefined && (!ok || !label.startsWith("TRY"))) console.log(`${label} ${a.id} 1:${d} ${pose} ${boxOk ? "" : "BBOX "}| ${rows.map((r) => `${r.v} iou ${r.iou.toFixed(3)} h ${r.h.toFixed(4)}${r.ok ? "" : " MISS"}`).join(" | ")} ${ok ? "PASS" : "FAIL"}`);
    }
  }
  return failed;
}
const clock = Date.now();
const failing = new Set<string>();
const failedBefore = measure(original, "BEFORE", scales, failing);
console.log(`measured in ${((Date.now() - clock) / 1000).toFixed(0)} s`);
console.log(`${asset.id}: ${failedBefore} of ${scales.length * poses.length} row(s) fail before`);
if (failedBefore === 0 && !args.includes("--force")) process.exit(3);

const edits: (Span & { text: string })[] = [];
const root = span(text, 0, ["asset"]).start;
const log: string[] = [];
const marksOf = new Map<string, Map<string, number>>();
const farOf = new Map<string, Map<string, number>>();
const totalOf = new Map<string, number>();
const strays = new Set<string>();
const pins = new Set<string>();
const bonePins = new Set<string>();
const merges = new Map<string, string>();
const tried = new Set<string>();
type Quick = { key: string; d: string; shapes: string[]; solid?: string; region?: string; text: string };
/** 🖨️ The print findings (range ends, nominal scale, suitability under the default print profile) and the `volumes-feature` findings of an asset as it is, the two rule families a drawing that is turned into `body` shapes can newly miss. */
function quick(a: Json): Quick[] {
  const out: Quick[] = [];
  const named = (text: string): string[] => (/(?:feature|gap) of (\S+) is/.exec(text)?.[1] ?? "").split("+").filter((x) => x !== "");
  for (const i of validateRanges(a as never, DEFAULT_PRINT_PROFILE) as readonly Json[]) out.push({ key: `${i.code} ${i.path} ${named(i.message.en).join("+")} ${/ at (1:\d+)/.exec(i.message.en)?.[1] ?? ""}`, d: /representations\.(\d+)/.exec(i.path)?.[1] ?? "", shapes: named(i.message.en), text: `PRINT ${i.code} ${i.path}: ${i.message.en}` });
  for (const d of scales) {
    const s = measureSuitability(a as never, a.representations[d] as never, Number(d), DEFAULT_PRINT_PROFILE) as Json;
    for (const v of (s.violations ?? []) as Json[]) out.push({ key: `unsuitable ${d} ${v.check} ${[...v.shapes].sort().join("+")}`, d, shapes: v.shapes, text: `PRINT unsuitable 1:${d} ${v.check} ${v.shapes.join("+")} ${Number(v.measuredMm).toFixed(3)} mm` });
    for (const f of checkVolumes(a as never, { scale: Number(d), rules: ["volumes-feature", "volumes-thermal-coverage"] } as never) as readonly Json[]) {
      const solid = /Solid "([^"]+)"/.exec(f.message.en)?.[1];
      const region = /region "([^"]+)"/.exec(f.message.en)?.[1];
      out.push({ key: `${f.rule} ${d} ${solid ?? region ?? f.path}`, d, shapes: [], ...(solid === undefined ? {} : { solid }), ...(region === undefined ? {} : { region }), text: `VOLUMES ${f.rule} 1:${d} ${f.path}: ${f.message.en}` });
    }
  }
  return out;
}
const quickBefore = new Set(quick(original).map((q) => q.key));
/** 📌 Pins the solids behind the findings an asset has newly ({@link quick} against the file as it was) at a scale: the solids a newly thin `body` shape names, and every solid drawn by a shape of the bone of a solid that is newly below the thinnest drawing of its bone, so that those keep their hand-drawn shapes; the new findings and how many solids were pinned. */
function pinNew(d: string): { fresh: Quick[]; pinned: number } {
  const fresh = quick(asset).filter((q) => q.d === d && !quickBefore.has(q.key));
  const before = pins.size + bonePins.size + merges.size;
  let extra = 0;
  const shapesNow = VIEWPOINTS.flatMap((view) => asset.representations[d].geometry[view] as Json[]);
  const lists = ["body", "thermal", "structure"].flatMap((list) => (asset.volumes[d][list] ?? []) as Json[]);
  for (const q of fresh) {
    const pair = q.shapes.length === 2 && q.key.includes("gap") ? q.shapes.map((id) => shapesNow.filter((shape) => shape.id === id)) : [];
    if (pair.length === 2 && [...pair[0]!, ...pair[1]!].every((shape) => shape.kind === "body" && shape.bone === pair[0]![0]!.bone) && pair[0]!.length > 0 && pair[1]!.length > 0) {
      const into = (id: string): string => (merges.has(`${d} ${id}`) ? into(merges.get(`${d} ${id}`)!) : id);
      const [a, b] = [into(q.shapes[0]!), into(q.shapes[1]!)];
      if (a !== b) merges.set(`${d} ${b}`, a);
      continue;
    }
    if (pair.length === 2 && pair.flat().length > 0 && !tried.has(q.key)) {
      tried.add(q.key);
      const turnedOnes = pair.flat().filter((shape) => shape.kind === "body");
      if (turnedOnes.length === 0) bonePins.add(`${d} ${pair.flat()[0]!.bone}`);
      else for (const shape of pair.flat()) if (shape.kind !== "body") for (const view of VIEWPOINTS) strays.add(`${d} ${view} ${shape.id}`);
      if (turnedOnes.length === 0 || pair.flat().some((shape) => shape.kind !== "body")) { extra++; continue; }
    }
    for (const id of q.shapes) for (const shape of shapesNow) if (shape.id === id && shape.kind === "body") for (const solid of shape.of as string[]) pins.add(`${d} ${solid}`);
    const bone = q.solid === undefined ? undefined : lists.find((s) => s.id === q.solid)?.bone;
    if (bone !== undefined) bonePins.add(`${d} ${bone}`);
    if (q.region !== undefined) for (const shape of shapesNow) if (shape.kind === "body" && (shape.region === q.region || (shape.regions ?? []).includes(q.region))) for (const solid of shape.of as string[]) pins.add(`${d} ${solid}`);
  }
  return { fresh, pinned: pins.size + bonePins.size + merges.size - before + extra };
}
/** 🧹 The flat shapes (fills and outlines) without a solid that lie more than one smallest feature outside every solid in a view that misses the gate (`rows`: scale, pose and view), noted in {@link strays}; how many are new. */
function astrayIn(rows: readonly string[]): number {
  const before = strays.size;
  for (const row of rows) {
    const [d, pose, view] = row.split(" ") as [string, string, View];
    const feature = featureOf(Number(d) as never);
    const probe: Json = structuredClone(asset);
    (probe.representations[d].geometry[view] as Json[]).push(...(asset.volumes[d].body as Json[]).filter((s) => s.envelope !== true && s.texture !== true).map((s) => ({ kind: "body", id: `probe--${s.id}`, bone: s.bone, role: "detail", z: 0, filled: true, tone: 0.5, of: [s.id] })));
    const items = drawnAt(probe, d, pose)[view].map((item) => ({ shape: item.shape, rings: item.rings.filter((r) => r.length >= 2) })).filter((item) => item.rings.length > 0);
    const solids = items.filter((item) => (item.shape.id as string).startsWith("probe--"));
    for (const item of items) if (!(item.shape.id as string).startsWith("probe--") && ROLES.has(item.shape.role) && item.shape.cut !== true && item.shape.groundProjection !== true && FLAT.has(item.shape.kind) && outlineOf(item.rings, feature / 2).some((p) => !solids.some((o) => within(o.rings, p.x, p.y)) && Math.min(...solids.map((o) => edgeGap(p, o.rings))) > feature)) strays.add(`${d} ${view} ${item.shape.id}`);
  }
  return strays.size - before;
}
const edgeGap = (p: Point, rings: readonly Point[][]): number => {
  let best = Infinity;
  for (const ring of rings)
    for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) {
      const [a, b] = [ring[j]!, ring[i]!];
      const [ux, uy] = [b.x - a.x, b.y - a.y];
      const t = Math.max(0, Math.min(1, ((p.x - a.x) * ux + (p.y - a.y) * uy) / (ux * ux + uy * uy || 1)));
      best = Math.min(best, Math.hypot(a.x + t * ux - p.x, a.y + t * uy - p.y));
    }
  return best;
};
const outlineOf = (rings: readonly Point[][], step: number): Point[] => rings.flatMap((ring) => ring.flatMap((a, i) => {
  const b = ring[(i + 1) % ring.length]!;
  const n = Math.min(24, Math.max(1, Math.ceil(Math.hypot(b.x - a.x, b.y - a.y) / step)));
  return Array.from({ length: n }, (_, k) => ({ x: a.x + ((b.x - a.x) * k) / n, y: a.y + ((b.y - a.y) * k) / n }));
}));
/** 📐 How far a flat shape and the solids it stands for lie apart in one view: the larger of the two one-sided distances between the two filled regions. */
const apartOf = (shape: readonly Point[][], solids: readonly Point[][][], step: number): number => {
  if (shape.length === 0 || solids.length === 0) return shape.length === solids.length ? 0 : Infinity;
  let worst = 0;
  for (const p of outlineOf(shape, step)) if (!solids.some((rings) => within(rings, p.x, p.y))) worst = Math.max(worst, Math.min(...solids.map((rings) => edgeGap(p, rings))));
  for (const rings of solids) for (const p of outlineOf(rings, step)) if (!within(shape, p.x, p.y)) worst = Math.max(worst, edgeGap(p, shape));
  return worst;
};

/** 🪡 One scale drawn anew from the file as it is: the `count` shapes that leave their solids most turned into `body` shapes with the other shapes of their solids (`undefined`: every shape with a solid, every solid no shape stood for drawn and leftover shapes taken out, as the plant tool does). */
function convert(d: string, count: number | undefined): { edits: (Span & { text: string })[]; log: string[] } {
  const edits: (Span & { text: string })[] = [];
  const log: string[] = [];
  asset.volumes[d] = structuredClone(original.volumes[d]);
  asset.representations[d] = structuredClone(original.representations[d]);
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
  type Use = { shape: Json; at: number; solids: Json[] };
  const uses: Record<View, Use[]> = { elevation: [], front: [], plan: [] };
  const gone: Record<View, Set<number>> = { elevation: new Set(), front: new Set(), plan: new Set() };
  const under: Record<View, { solid: Json; z: number | undefined; before: number; covers: number[] }[]> = { elevation: [], front: [], plan: [] };
  for (const view of VIEWPOINTS) {
    const shapes = geometry[view];
    const items = drawn[view];
    const ringsOf = new Map(items.map((item) => [item.shape.id as string, item.rings.filter((r) => r.length >= 3)]));
    if (new Set(shapes.map((s) => s.id)).size !== shapes.length) throw new Error(`1:${d} ${view}: two shapes share an id`);
    const cands = shapes.map((shape, at) => ({ shape, at, rings: ringsOf.get(shape.id) ?? [] })).filter((c) => (FLAT.has(c.shape.kind) || DRAWN.has(c.shape.kind)) && ROLES.has(c.shape.role) && c.shape.filled === true && c.shape.cut !== true && c.shape.groundProjection !== true && !kept.has(c.shape.id) && c.rings.length > 0).map((c) => ({ ...c, box: boxOf(c.rings), area: areaOf(c.rings), drawn: c.shape.kind === "member", mask: maskOf(c.rings) }));
    const linesOf = new Map(items.map((item) => [item.shape.id as string, item.rings.filter((r) => r.length >= 2)]));
    const strokes = shapes.map((shape, at) => ({ shape, at, lines: linesOf.get(shape.id) ?? [] })).filter((c) => FLAT.has(c.shape.kind) && ROLES.has(c.shape.role) && c.shape.filled !== true && c.shape.cut !== true && c.shape.groundProjection !== true && !kept.has(c.shape.id) && c.lines.length > 0);
    const named = new Set<string>(shapes.filter((s) => s.kind === "body").flatMap((s) => s.of as string[]));
    const unfollowed: string[] = [];
    const byShape = new Map<number, Json[]>();
    const bare: string[] = [];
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
      const rated = cands.filter((c) => c.box[0] <= x1 && c.box[2] >= x0 && c.box[1] <= y1 && c.box[3] >= y0).map((c) => ({ ...c, cover: samples.filter((p) => masked(c.mask, p.x, p.y)).length / samples.length, match: matchOf(c.shape, solid), own: Number(c.shape.id === solid.id) * 2 + Number(solid.id.startsWith(`${c.shape.id}-`) || c.shape.id.startsWith(`${solid.id}-`)) })).filter((c) => c.cover >= 0.5 || c.own > 0);
      const best = rated.filter((c) => c.match > 0).sort((a, b) => b.own - a.own || b.match - a.match || Number(b.cover >= 0.8) - Number(a.cover >= 0.8) || Number(b.shape.bone === solid.bone) - Number(a.shape.bone === solid.bone) || Math.round(b.cover * 20) - Math.round(a.cover * 20) || a.area - b.area || b.shape.z - a.shape.z)[0];
      if (best?.drawn === true) continue;
      if (best !== undefined) byShape.set(best.at, [...(byShape.get(best.at) ?? []), solid]);
      else if (solid.slender === true && rated.length === 0) unfollowed.push(solid.id);
      else under[view].push({ solid, z: rated.length === 0 ? (bare.push(solid.id), undefined) : Math.min(...rated.map((c) => c.shape.z)), before: rated.length === 0 ? shapes.length : Math.min(...rated.map((c) => c.at)), covers: rated.map((c) => c.at) });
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
      if (!args.includes("--marks") || byShape.has(c.at) || !under[view].includes(u)) continue;
      byShape.set(c.at, [u.solid]);
      under[view].splice(under[view].indexOf(u), 1);
      [marks, farthest] = [marks + 1, Math.max(farthest, apart)];
    }
    if (marks > 0) log.push(`1:${d} ${view}: ${marks} mark(s) beside their solid take the nearest solid of their material that no shape stood for, at most ${(farthest * 1000).toFixed(0)} mm away`);
    let shared = 0;
    for (const c of cands.filter((x) => !x.drawn && !byShape.has(x.at))) {
      const mine = body.filter((solid) => free(solid) && solid.bone === c.shape.bone && solid.slender !== true).filter((solid) => {
        const rings = ringsOf.get(`probe--${solid.id}`) ?? [];
        const samples = rings.length === 0 ? [] : samplesOf(rings);
        return samples.length > 0 && samples.filter((p) => masked(c.mask, p.x, p.y)).length >= 0.5 * samples.length;
      });
      if (mine.length === 0) continue;
      byShape.set(c.at, mine);
      shared++;
    }
    if (shared > 0) log.push(`1:${d} ${view}: ${shared} flat shape(s) without a solid of their own (a fill between parts) stand for the solids of their bone that they cover by half or more, with the shapes that draw those solids`);
    for (const [at, solids] of byShape) uses[view].push({ shape: shapes[at]!, at, solids });
    const idle: string[] = [];
    const fills = shapes.map((shape, at) => ({ shape, at, rings: ringsOf.get(shape.id) ?? [] })).filter((f) => f.shape.filled === true && f.rings.length > 0).map((f) => {
      const masks = byShape.has(f.at) ? byShape.get(f.at)!.filter((s) => solidRings.has(s.id)).map((s) => solidMask.get(s.id) ?? solidMask.set(s.id, maskOf(solidRings.get(s.id)!)).get(s.id)!) : [maskOf(f.rings)];
      return { ...f, masks, box: masks.reduce((b, m) => [Math.min(b[0]!, m.box[0]), Math.min(b[1]!, m.box[1]), Math.max(b[2]!, m.box[2]), Math.max(b[3]!, m.box[3])], [Infinity, Infinity, -Infinity, -Infinity]) };
    }).sort((a, b) => b.shape.z - a.shape.z || b.at - a.at);
    const spare = cands.filter((x) => !x.drawn && !byShape.has(x.at));
    const spareAt = new Set(spare.map((c) => c.at));
    const astray = [...spare, ...shapes.map((shape, at) => ({ shape, at })).filter((c) => FLAT.has(c.shape.kind) && ROLES.has(c.shape.role) && c.shape.filled !== true)].filter((c) => strays.has(`${d} ${view} ${c.shape.id}`));
    for (const c of astray) gone[view].add(c.at);
    if (astray.length > 0) log.push(`1:${d} ${view}: ${astray.length} flat shape(s) or outline(s) without a solid taken out, in a pose they lie more than one smallest feature outside the body: ${astray.map((c) => c.shape.id).join(", ")}`);
    for (const c of spare.filter((x) => !astray.includes(x))) {
      const samples = samplesOf(c.rings);
      const same = samples.filter((p) => {
        const top = fills.find((f) => f.at !== c.at && !gone[view].has(f.at) && f.box[0]! <= p.x && f.box[2]! >= p.x && f.box[1]! <= p.y && f.box[3]! >= p.y && f.masks.some((mask) => masked(mask, p.x, p.y)));
        return top !== undefined && (top.shape.z > c.shape.z || (top.shape.z === c.shape.z && top.at > c.at) || (!spareAt.has(top.at) && ((top.shape.tone === c.shape.tone && top.shape.role === c.shape.role) || (byShape.get(top.at) ?? []).some((solid) => matchOf(c.shape, solid) === 2))));
      }).length;
      if (same >= 0.98 * samples.length) gone[view].add(c.at);
      else idle.push(c.shape.id);
    }
    if (gone[view].size > 0) log.push(`1:${d} ${view}: ${gone[view].size} flat shape(s) left out, the drawing shows the same without them (a shape painted later covers them, or the shape under them has their tone or draws their material): ${[...gone[view]].map((at) => shapes[at]!.id).join(", ")}`);
    if (idle.length > 0) log.push(`1:${d} ${view}: ${idle.length} flat shape(s) stay, no solid is theirs: ${idle.slice(0, 12).join(", ")}${idle.length > 12 ? ", …" : ""}`);
  }
  const blocked = new Set<string>([...pins].filter((pin) => pin.startsWith(`${d} `)).map((pin) => pin.slice(d.length + 1)));
  for (const view of VIEWPOINTS) for (const use of uses[view]) if (bonePins.has(`${d} ${use.shape.bone}`)) for (const solid of use.solids) blocked.add(solid.id);
  for (let grown = true; grown; ) {
    grown = false;
    for (const view of VIEWPOINTS) for (const use of uses[view]) if (use.solids.some((solid) => blocked.has(solid.id))) for (const solid of use.solids) if (!blocked.has(solid.id)) grown = Boolean(blocked.add(solid.id));
  }
  const unpinned = (use: { shape: Json; solids: Json[] }): boolean => !use.solids.some((solid) => blocked.has(solid.id));
  for (const view of VIEWPOINTS) uses[view] = uses[view].filter(unpinned);
  if (count !== undefined) {
    const feature = featureOf(Number(d) as never);
    const calm = asset.presentation.defaultPose as string;
    if (!marksOf.has(d)) {
      const marks = new Map<string, number>();
      const far = new Map<string, number>();
      const ringsAt = (pose: string): Record<View, Map<string, Point[][]>> => {
        const state = pose === calm ? drawn : drawnAt(probe, d, pose);
        return Object.fromEntries(VIEWPOINTS.map((view) => [view, new Map(state[view].map((item) => [item.shape.id as string, item.rings.filter((r) => r.length >= 3)]))])) as never;
      };
      const apart = (state: Record<View, Map<string, Point[][]>>, view: View, use: Use): number => apartOf(state[view].get(use.shape.id) ?? [], use.solids.map((s) => state[view].get(`probe--${s.id}`) ?? []).filter((rings) => rings.length > 0), feature / 2);
      const atRest = ringsAt(calm);
      const base = new Map<string, number>();
      for (const view of VIEWPOINTS) for (const use of uses[view]) base.set(`${view} ${use.shape.id}`, use.shape.filled === true ? apart(atRest, view, use) : 0);
      for (const [key, value] of base) [marks.set(key, 0), far.set(key, value)];
      for (const pose of poses.filter((p) => p !== calm)) {
        const state = ringsAt(pose);
        for (const view of VIEWPOINTS) for (const use of uses[view]) if (use.shape.filled === true) {
          const [key, gap] = [`${view} ${use.shape.id}`, apart(state, view, use)];
          marks.set(key, Math.max(marks.get(key)!, gap - base.get(key)!));
          far.set(key, Math.max(far.get(key)!, gap));
        }
      }
      marksOf.set(d, marks);
      farOf.set(d, far);
    }
    const [marks, far] = [marksOf.get(d)!, farOf.get(d)!];
    const ranked = VIEWPOINTS.flatMap((view) => uses[view].filter(unpinned).map((use) => ({ view, use, mark: Math.max(marks.get(`${view} ${use.shape.id}`)!, far.get(`${view} ${use.shape.id}`)! - feature), far: far.get(`${view} ${use.shape.id}`)! }))).sort((x, y) => y.mark - x.mark || y.far - x.far);
    totalOf.set(d, ranked.length);
    const first = ranked.slice(0, count);
    const chosen = new Set<string>(first.flatMap((entry) => entry.use.solids.map((solid) => solid.id as string)));
    for (let grown = true; grown; ) {
      grown = false;
      for (const view of VIEWPOINTS) for (const use of uses[view]) if (unpinned(use) && use.solids.some((s) => chosen.has(s.id))) for (const solid of use.solids) if (!chosen.has(solid.id)) grown = Boolean(chosen.add(solid.id));
    }
    const all = VIEWPOINTS.reduce((sum, view) => sum + uses[view].length, 0);
    for (const view of VIEWPOINTS) {
      uses[view] = uses[view].filter((use) => unpinned(use) && use.solids.some((s) => chosen.has(s.id)));
      under[view] = under[view].filter((u) => u.covers.some((at) => uses[view].some((use) => use.at === at)));
      gone[view].clear();
    }
    log.length = 0;
    log.push(`1:${d}: the ${first.length} shape(s) that leave their solids most in a pose (view, name, millimetres farther than in the default pose or beyond one feature): ${first.map((entry) => `${entry.view} ${entry.use.shape.id} ${(entry.mark * 1000).toFixed(0)}`).join(", ") || "-"}; turned with the other shapes of their solids: ${VIEWPOINTS.reduce((sum, view) => sum + uses[view].length, 0)} of ${all} shapes with solids`);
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
      base.filled = true;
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
      const { role, ...others } = look;
      next.push({ at: before, rank: 0, changed: true, shape: { id: fresh(`${first.bone}-${first.material}`), bone: first.bone, role, z: round(z === undefined ? (twin?.z ?? 1) : z - 0.001, 6), filled: true, ...others, kind: "body", of: names(solids) } });
      added++;
    }
    let joined = 0;
    for (let i = next.length - 1; i >= 0; i--) {
      const target = merges.get(`${d} ${next[i]!.shape.id}`);
      const host = target === undefined ? undefined : next.find((n) => n.shape.id === target);
      if (host === undefined || host.shape.kind !== "body" || next[i]!.shape.kind !== "body" || host.shape.bone !== next[i]!.shape.bone) continue;
      host.shape = { ...host.shape, of: [...new Set([...host.shape.of, ...next[i]!.shape.of])] };
      host.changed = true;
      next.splice(i, 1);
      joined++;
    }
    if (joined > 0) log.push(`1:${d} ${view}: ${joined} body shape(s) drawn as one mass with their neighbour of the same bone, the gap between the two is below what prints`);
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
  return { edits, log };
}

for (const d of args.includes("--all-scales") ? scales : scales.filter((x) => failing.has(x))) {
  const attempt = (count: number | undefined): { turned: ReturnType<typeof convert>; left: number } => {
    const turned = convert(d, count);
    try {
      return { turned, left: measure(asset, `TRY ${count ?? "all"}`, [d]) };
    } catch (error) {
      console.log(`TRY ${count ?? "all"} 1:${d} cannot be measured: ${(error as Error).message.slice(0, 160)}`);
      return { turned, left: Infinity };
    }
  };
  const search = (): { kept: ReturnType<typeof attempt>; words: string } => {
    let kept = attempt(Infinity);
    let words = `every shape with a solid turned (${totalOf.get(d)})`;
    if (kept.left === Infinity) {
      for (const share of [0.75, 0.5, 0.35, 0.25, 0.15, 0.08, 0.04]) {
        const count = Math.max(1, Math.round(share * totalOf.get(d)!));
        const part = attempt(count);
        if (part.left < kept.left) [kept, words] = [part, `the ${count} shape(s) of ${totalOf.get(d)} that leave their solids most turned (with every shape turned the drawing of a pose cannot be united and measured)`];
        if (kept.left === 0) break;
      }
      if (kept.left > 0) kept = attempt(0);
      return { kept, words: kept.left === 0 ? words : "no shape turned: no choice of shapes could be measured and passed" };
    }
    if (kept.left > 0) {
      [kept, words] = [attempt(undefined), "every shape with a solid turned, every solid drawn, leftover shapes taken out"];
      for (let round = 0; kept.left > 0 && round < 3; round++) {
        const rows: string[] = [];
        measure(asset, undefined, [d], undefined, rows);
        if (astrayIn(rows) === 0) break;
        [kept, words] = [attempt(undefined), "every shape with a solid turned, every solid drawn, leftover shapes and shapes outside the body taken out"];
      }
    }
    else {
      let [low, high] = [0, totalOf.get(d)!];
      while (high - low > 1) {
        const middle = Math.floor((low + high) / 2);
        if (attempt(middle).left === 0) high = middle;
        else low = middle;
      }
      [kept, words] = [attempt(high), `the ${high} shape(s) of ${totalOf.get(d)} that leave their solids most turned, one fewer leaves a failing row`];
    }
    return { kept, words };
  };
  let { kept, words } = search();
  for (let round = 0; kept.left === 0 && round < 4; round++) {
    const { fresh, pinned } = pinNew(d);
    if (fresh.length === 0) break;
    log.push(`1:${d}: ${fresh.length} new print or feature finding(s) with these shapes turned, ${pinned} solid(s) or bone(s) keep their hand-drawn shapes or shape(s) join their neighbour: ${fresh.map((q) => q.key).join("; ")}`);
    if (pinned === 0) break;
    const again = search();
    if (again.kept.left > 0) {
      log.push(`1:${d}: with those solids hand-drawn ${again.kept.left} row(s) fail, so they are turned after all and the findings stay`);
      for (const set of [pins, bonePins, strays]) for (const pin of [...set]) if (pin.startsWith(`${d} `)) set.delete(pin);
      ({ kept, words } = search());
      break;
    }
    ({ kept, words } = again);
  }
  edits.push(...kept.turned.edits);
  log.push(...kept.turned.log, `1:${d}: ${kept.left} failing row(s) with ${words}`);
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

const missed: string[] = [];
const failed = measure(asset, "AFTER", scales, undefined, missed);
for (const q of quick(asset)) console.log(`${quickBefore.has(q.key) ? "OLD" : "NEW"} ${q.text}`);
/** 🔎 Where a view that misses the gate parts from the body: the solids whose outline lies farthest outside every filled shape, and the filled shapes whose outline lies farthest outside every solid (millimetres). */
function why(d: string, pose: string, view: View): string {
  const probe: Json = structuredClone(asset);
  (probe.representations[d].geometry[view] as Json[]).push(...(asset.volumes[d].body as Json[]).filter((s) => s.envelope !== true && s.texture !== true).map((s) => ({ kind: "body", id: `probe--${s.id}`, bone: s.bone, role: "detail", z: 0, filled: true, tone: 0.5, of: [s.id] })));
  const items = drawnAt(probe, d, pose)[view].map((item) => ({ id: item.shape.id as string, shape: item.shape, rings: item.rings.filter((r) => r.length >= 2) })).filter((item) => item.rings.length > 0);
  const solids = items.filter((item) => item.id.startsWith("probe--"));
  const shapes = items.filter((item) => !item.id.startsWith("probe--") && item.shape.filled === true && ROLES.has(item.shape.role));
  const step = featureOf(Number(d) as never) / 2;
  const beyond = (own: typeof items, others: typeof items): string => own.map((item) => ({ id: item.id.replace(/^probe--/, ""), gap: outlineOf(item.rings, step).reduce((worst, p) => (others.some((o) => within(o.rings, p.x, p.y)) ? worst : Math.max(worst, Math.min(...others.map((o) => edgeGap(p, o.rings))))), 0) })).sort((a, b) => b.gap - a.gap).slice(0, 5).filter((x) => x.gap > step / 2).map((x) => `${x.id} ${(x.gap * 1000).toFixed(0)}`).join(", ") || "-";
  const m = measureAsset(asset as never, Number(d), pose, undefined, featureOf(Number(d) as never)).views[view];
  const [inked, truth] = [[...m.filled, ...m.outlines] as unknown as Point[][][], m.reference as unknown as Point[][][]];
  const any = items.filter((item) => !item.id.startsWith("probe--"));
  const nearest = (own: typeof items, p: Point): string => own.map((item) => ({ id: item.id.replace(/^probe--/, ""), gap: within(item.rings, p.x, p.y) ? 0 : edgeGap(p, item.rings) })).sort((x, y) => x.gap - y.gap).slice(0, 3).map((x) => `${x.id} ${(x.gap * 1000).toFixed(0)}`).join(", ");
  const farthest = (own: Point[][][], others: Point[][][]): string => {
    let [worst, at] = [0, undefined as Point | undefined];
    for (const group of own) for (const p of outlineOf(group, step)) if (!others.some((o) => within(o, p.x, p.y))) {
      const gap = Math.min(...others.map((o) => edgeGap(p, o)));
      if (gap > worst) [worst, at] = [gap, p];
    }
    return at === undefined ? "-" : `${(worst * 1000).toFixed(0)} mm at (${at.x.toFixed(3)}, ${at.y.toFixed(3)}), nearest shapes ${nearest(any, at)}, nearest solids ${nearest(solids, at)}`;
  };
  return `WHY 1:${d} ${pose} ${view}: solids beyond the drawing: ${beyond(solids, shapes)}; shapes beyond the body: ${beyond(shapes, solids)}; drawing farthest outside the reference: ${farthest(inked, truth)}; reference farthest outside the drawing: ${farthest(truth, inked)}`;
}
for (const row of missed) console.log(why(...(row.split(" ") as [string, string, View])));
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

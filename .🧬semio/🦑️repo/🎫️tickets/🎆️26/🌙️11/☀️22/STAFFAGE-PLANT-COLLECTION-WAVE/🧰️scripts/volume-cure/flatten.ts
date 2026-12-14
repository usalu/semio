/** 🖨️ Writes every `body` shape of a drawing out as the `path` its solids cast in the default pose: the rings the evaluator draws for the shape (the union of the projected outlines of its solids) become the subpaths of a path on the same bone, in the coordinates of that bone in that view, with every other property kept. The drawing of the default pose stays the projection of the body point for point, and the asset is drawn like every hand-drawn plant in its other poses (an outline that turns with its bone) instead of being held to the body in every pose, which a plant whose wood and finest scale are drawn by hand cannot keep. A view that places a shape by more than its bone alone (a pose that turns the bone out of the paper) is met by correcting every corner with what the evaluation of the written path still misses. The written document is evaluated again and every corner of the old and of the new outline must lie within 0.2 mm of the other outline, else nothing is written. Usage: bun flatten.ts <slug>|--file <json> --out <json> [--scales 100,200,500]
 * @see ./typify.ts
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️catalog-silhouette/🥒️.feature */
import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { catalogFile, read, write, type Json } from "./lib.ts";

const args = process.argv.slice(2);
const flag = (name: string): string | undefined => (args.includes(name) ? args[args.indexOf(name) + 1] : undefined);
const file = args[0] === "--file" ? args[1]! : catalogFile(args[0]!);
const { doc, indent } = read(file);
const asset = doc.asset as Json;
type Point = { x: number; y: number };
type Drawn = Record<string, readonly { shape: Json; rings: Point[][] }[]>;
const drawn = (d: number): Drawn => evaluate(asset as never, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: d } } as never).shapes as never;
const r4 = (x: number): number => Math.round(x * 1e4) / 1e4 + 0;
const report: string[] = [];
for (const d of (flag("--scales") ?? "50,100,200,500").split(",").map(Number)) {
  const geometry = asset.representations[String(d)]?.geometry as Record<string, Json[]> | undefined;
  if (geometry === undefined || !Object.values(geometry).some((shapes) => shapes.some((s) => s.kind === "body"))) continue;
  const before = drawn(d);
  const probes: Record<string, Json[]> = {};
  for (const [view, shapes] of Object.entries(geometry)) {
    probes[view] = [...new Set(shapes.filter((s) => s.kind === "body").map((s) => s.bone as string))].map((bone) => ({ kind: "path", id: `flatten-probe-${bone}`, bone, role: "detail", z: 0, filled: true, tone: 0.5, d: "M 0 0 L 1 0 L 0 1 Z" }));
    shapes.push(...probes[view]!);
  }
  const probed = drawn(d);
  type Flat = { view: string; shape: Json; rings: Point[][]; local: [number, number][][]; inverse: (u: number, v: number) => [number, number] };
  const flats: Flat[] = [];
  let points = 0;
  const say = (flat: Flat): void => { flat.shape.d = flat.local.map((ring) => `M ${ring.map(([x, y]) => `${r4(x)} ${r4(y)}`).join(" L ")} Z`).join(" "); };
  for (const [view, shapes] of Object.entries(geometry)) {
    shapes.splice(shapes.length - probes[view]!.length, probes[view]!.length);
    shapes.forEach((shape, at) => {
      if (shape.kind !== "body") return;
      const rings = before[view]!.find((item) => item.shape.id === shape.id)!.rings.filter((ring) => ring.length >= 3);
      const [o, a, b] = probed[view]!.find((item) => item.shape.id === `flatten-probe-${shape.bone}`)!.rings[0]!;
      const [ex, ey] = [{ x: a!.x - o!.x, y: a!.y - o!.y }, { x: b!.x - o!.x, y: b!.y - o!.y }];
      const det = ex.x * ey.y - ey.x * ex.y;
      if (rings.length === 0 || !(Math.abs(det) > 1e-9)) throw new Error(`${view} ${shape.id} of 1:${d}: ${rings.length === 0 ? "its solids cast no outline" : "its bone lies along the view"}`);
      const inverse = (u: number, v: number): [number, number] => [(ey.y * u - ey.x * v) / det, (ex.x * v - ex.y * u) / det];
      const { kind: _kind, of: _of, ...rest } = shape;
      const flat: Flat = { view, shape: { ...rest, kind: "path", d: "" }, rings, local: rings.map((ring) => ring.map((p) => inverse(p.x - o!.x, p.y - o!.y))), inverse };
      say(flat);
      shapes[at] = flat.shape;
      flats.push(flat);
      points += rings.reduce((sum, ring) => sum + ring.length, 0);
    });
  }
  const off = (p: Point, rings: readonly Point[][]): number => {
    let best = Infinity;
    for (const ring of rings)
      for (let i = 0; i < ring.length; i++) {
        const [a, b] = [ring[i]!, ring[(i + 1) % ring.length]!];
        const [ux, uy] = [b.x - a.x, b.y - a.y];
        const t = Math.max(0, Math.min(1, ((p.x - a.x) * ux + (p.y - a.y) * uy) / (ux * ux + uy * uy || 1)));
        best = Math.min(best, Math.hypot(a.x + t * ux - p.x, a.y + t * uy - p.y));
      }
    return best;
  };
  const settle = (correct: boolean): number => {
    const after = drawn(d);
    let worst = 0;
    for (const flat of flats) {
      const got = after[flat.view]!.find((item) => item.shape.id === flat.shape.id)!.rings;
      let far = 0;
      for (const [from, to] of [[flat.rings, got], [got, flat.rings]] as const) for (const ring of from) for (const p of ring) far = Math.max(far, off(p, to));
      worst = Math.max(worst, far);
      if (!correct || far <= 1e-4 || got.length !== flat.rings.length || got.some((ring, i) => ring.length !== flat.rings[i]!.length)) continue;
      flat.local = flat.local.map((ring, i) => ring.map(([x, y], j) => { const [dx, dy] = flat.inverse(flat.rings[i]![j]!.x - got[i]![j]!.x, flat.rings[i]![j]!.y - got[i]![j]!.y); return [x + dx, y + dy] as [number, number]; }));
      say(flat);
    }
    return worst;
  };
  let worst = Infinity;
  for (let round = 0; round < 5 && worst > 1e-4; round++) worst = settle(true);
  if (worst > 1e-4) worst = settle(false);
  const count = flats.length;
  if (worst > 2e-4) throw new Error(`1:${d}: a written outline lies ${worst} m off the outline of the body`);
  report.push(`${asset.id} 1:${d}: ${count} body shapes written as paths (${points} points), at most ${(worst * 1000).toFixed(2)} mm off the outline of the body`);
}
write(flag("--out")!, doc, indent);
console.log(report.join("\n") || `${asset.id}: no body shape`);

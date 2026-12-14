/** 🫒 Olive tree. (1) Trunk bark: the region stated 7.22 m², the 1:50 body carries 8.57 m² (butt, buttress roots, stem and fork); the region now states the surface of the finest body. (2) 1:200: the swollen butt hovered 44 mm over the ground on a translation while its drawing and its member stood on the ground; the butt now stands on the ground with a level plinth section and no translation (its lowest section was tilted, one edge on the ground and the other 87 mm above it). (3) 1:200: the member of the lower east fruiting shoots ran past the crown mass that hides the shoots; it ends where that mass ends (length given, default 0.72 = unchanged). (4) 1:50, 1:100, 1:200: olive clusters that hung free of the foliage (up to 26 mm) are moved along the shortest way until they touch the lobe or shoot that carries them, and the fruit marks of the three views that show such a cluster move with it. Usage: bun cure-olive.ts <out json> [spur length] [--in <json>]
 * @see ./lib.ts */
import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { catalogFile, dot, len, meshGap, mul, pointsOf, r5, read, sub, worldOf, write, type Json, type V3 } from "./lib.ts";

const { doc, indent } = read(process.argv.includes("--in") ? process.argv[process.argv.indexOf("--in") + 1]! : catalogFile("olive-tree"));
const asset = doc.asset;
const spur = Number(process.argv[3] ?? 0.72);
(asset.thermal.regions as Json[]).find((r) => r.id === "trunk-bark")!.areaM2 = 8.57;
const v200 = asset.volumes["200"];
const butt = (v200.body as Json[]).find((s) => s.id === "root-plate")!;
const lift = butt.transform.translation[0] as number;
butt.sections = [{ ...butt.sections[0], rotation: [0.70711, 0, 0.70711, 0] }, ...(butt.sections as Json[]).map((s) => ({ ...s, at: [r5(s.at[0] + lift), s.at[1], s.at[2]] }))];
delete butt.transform;
const pith = (v200.structure as Json[]).find((s) => s.id === "member-root-plate")!;
pith.sections = [{ ...pith.sections[0], rotation: [0.70711, 0, 0.70711, 0] }, ...(pith.sections as Json[]).slice(1)];
for (const view of ["elevation", "front"]) {
  const shapes = asset.representations["200"].geometry[view] as Json[];
  const at = shapes.findIndex((s) => s.id === "root-plate-mass");
  const { kind: _kind, d: _d, points: _points, closed: _closed, ...rest } = shapes[at]!;
  shapes[at] = { kind: "body", ...rest, of: ["root-plate"] };
}
const member = (v200.structure as Json[]).find((s) => s.id === "member-spur-e1")!;
const was = member.sections.at(-1).at[0] as number;
member.sections.at(-1).at[0] = spur;
const moved: Record<string, { count: number; most: number }> = {};
const FLAT: Record<string, (q: V3) => [number, number]> = { elevation: (q) => [q[0], q[1]], front: (q) => [q[2], q[1]], plan: (q) => [q[0], q[2]] };
const centresOf = (d: number): Map<string, [number, number]> => {
  const state = evaluate(asset as never, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: d } } as never);
  const out = new Map<string, [number, number]>();
  for (const view of Object.keys(FLAT)) for (const item of state.shapes[view as never] as readonly { shape: Json; rings: { x: number; y: number }[][] }[]) {
    if (item.shape.region !== "fruit") continue;
    const points = item.rings.flat();
    out.set(`${view}/${item.shape.id}`, [(Math.min(...points.map((q) => q.x)) + Math.max(...points.map((q) => q.x))) / 2, (Math.min(...points.map((q) => q.y)) + Math.max(...points.map((q) => q.y))) / 2]);
  }
  return out;
};
const shift = (shape: Json, by: readonly [number, number]): void => {
  if (shape.kind === "ellipse" || shape.kind === "circle") { shape.cx = Math.round((shape.cx + by[0]) * 1e4) / 1e4; shape.cy = Math.round((shape.cy + by[1]) * 1e4) / 1e4; return; }
  if (shape.kind !== "path" || !/^[MCLZ\d\s.-]+$/.test(shape.d)) throw new Error(`fruit mark ${shape.id} is no ellipse and no absolute path`);
  let k = 0;
  shape.d = (shape.d as string).replace(/-?\d+(\.\d+)?/g, (x) => String(Math.round((Number(x) + by[k++ % 2]!) * 1e4) / 1e4));
};
const marks: Record<string, { moved: number; most: number }> = {};
for (const d of [50, 100, 200]) {
  const worlds = worldOf(asset, d).worlds;
  const drawn = centresOf(d);
  const went = new Map<string, { from: V3; delta: V3 }>();
  const frames = worldOf(asset, d).frames;
  const boxes = new Map(worlds.map((w) => { const p = pointsOf(w); return [w.id, [0, 1, 2].map((k) => [Math.min(...p.map((q) => q[k]!)), Math.max(...p.map((q) => q[k]!))])] as const; }));
  moved[d] = { count: 0, most: 0 };
  for (const fruit of worlds.filter((w) => w.id.startsWith("fruit"))) {
    const fb = boxes.get(fruit.id)!;
    let best = { gap: Infinity, a: [0, 0, 0] as V3, b: [0, 0, 0] as V3 };
    for (const other of worlds) {
      if (other.id.startsWith("fruit")) continue;
      const ob = boxes.get(other.id)!;
      if ([0, 1, 2].some((k) => fb[k]![0]! > ob[k]![1]! + 0.2 || ob[k]![0]! > fb[k]![1]! + 0.2)) continue;
      const g = meshGap(fruit, other);
      if (g.gap < best.gap) best = g;
    }
    if (!(best.gap > 1e-4) || best.gap === Infinity) continue;
    const delta = mul(sub(best.b, best.a), 1 + 0.0005 / best.gap);
    const f = frames[fruit.bone!]!;
    const solid = (asset.volumes[String(d)].body as Json[]).find((s) => s.id === fruit.id)!;
    solid.transform.translation = (solid.transform.translation as V3).map((x, k) => Math.round((x + dot(delta, [f.u, f.v, f.w][k]!)) * 1e6) / 1e6);
    went.set(fruit.id, { from: [0, 1, 2].map((k) => (fb[k]![0]! + fb[k]![1]!) / 2) as V3, delta });
    moved[d]!.count++;
    moved[d]!.most = Math.max(moved[d]!.most, len(delta));
  }
  const geometry = asset.representations[String(d)].geometry as Record<string, Json[]>;
  const wanted = new Map<string, [number, number]>();
  for (const [view, flat] of Object.entries(FLAT)) for (const shape of geometry[view]!) {
    const at = drawn.get(`${view}/${shape.id}`);
    if (at === undefined) continue;
    const near = [...went.values()].map((w) => ({ w, gap: Math.hypot(flat(w.from)[0] - at[0], flat(w.from)[1] - at[1]) })).sort((a, b) => a.gap - b.gap)[0];
    if (near === undefined || near.gap > 0.008) continue;
    const by = flat(near.w.delta);
    wanted.set(`${view}/${shape.id}`, [at[0] + by[0], at[1] + by[1]]);
  }
  const probe = 0.01;
  const step = (by: readonly [number, number]): Map<string, [number, number]> => {
    for (const view of Object.keys(FLAT)) for (const shape of geometry[view]!) if (wanted.has(`${view}/${shape.id}`)) shift(shape, by);
    return centresOf(d);
  };
  const [px, py] = [step([probe, 0]), step([-probe, probe])];
  step([0, -probe]);
  marks[d] = { moved: 0, most: 0 };
  for (const view of Object.keys(FLAT)) for (const shape of geometry[view]!) {
    const key = `${view}/${shape.id}`;
    const to = wanted.get(key);
    if (to === undefined) continue;
    const [at, ax, ay] = [drawn.get(key)!, px.get(key)!, py.get(key)!];
    const [a, b, c, e] = [(ax[0] - at[0]) / probe, (ay[0] - at[0]) / probe, (ax[1] - at[1]) / probe, (ay[1] - at[1]) / probe];
    const det = a * e - b * c;
    const [u, v] = [to[0] - at[0], to[1] - at[1]];
    shift(shape, [(e * u - b * v) / det, (a * v - c * u) / det]);
    marks[d]!.moved++;
    marks[d]!.most = Math.max(marks[d]!.most, Math.hypot(u, v));
  }
  const after = centresOf(d);
  for (const [key, to] of wanted) { const got = after.get(key)!; if (Math.hypot(got[0] - to[0], got[1] - to[1]) > 3e-4) throw new Error(`fruit mark ${key} of 1:${d} is ${Math.hypot(got[0] - to[0], got[1] - to[1])} m off its fruit`); }
}
const mm = (x: number): string => (x * 1000).toFixed(0);
for (const d of [50, 100, 200]) {
  const m = moved[d]!;
  if (m.count === 0) continue;
  asset.volumes[String(d)].decisions.push({
    en: `Olive clusters at 1:${d}: ${m.count} clusters hung free of the foliage; each is moved along the shortest way, at most ${mm(m.most)} mm, until it touches the lobe or shoot that carries it, so the body is one object. ${marks[d]!.moved} fruit marks of the three views that show such a cluster move with it, at most ${mm(marks[d]!.most)} mm in the view.`,
    de: `Olivenbüschel in 1:${d}: ${m.count} Büschel hingen frei neben dem Laub; jedes ist auf dem kürzesten Weg, höchstens ${mm(m.most)} mm, verschoben, bis es die Laubmasse oder den Trieb berührt, der es trägt, der Körper ist damit ein Objekt. ${marks[d]!.moved} Fruchtmarken der drei Ansichten, die ein solches Büschel zeigen, wandern mit, höchstens ${mm(marks[d]!.most)} mm in der Ansicht.`,
  });
}
v200.decisions.push({
  en: `Butt at 1:200: the swollen butt stands on the ground with a level plinth of ${mm(lift)} mm under its former sections, whose lowest was tilted, and carries no translation; its outline in the side and front view is the projection of this solid (before: a tilted foot that stood on the ground at one edge only), and its member stands in it on a level lowest section too (tilted, one edge of it lay under the ground).${spur === was ? "" : ` The member of the lower east fruiting shoots ends at ${spur} m instead of ${was} m, where the crown mass that hides the shoots ends; the shoots themselves are below the smallest feature and not part of the body.`}`,
  de: `Stammfuß in 1:200: der verdickte Stammfuß steht mit einem waagrechten Sockel von ${mm(lift)} mm unter seinen bisherigen Schnitten, deren unterster geneigt war, auf dem Boden und trägt keine Verschiebung mehr; sein Umriss in Seiten- und Vorderansicht ist die Projektion dieses Körpers (zuvor: ein geneigter Fuß, der nur an einer Kante auf dem Boden stand), und sein Stab steht darin, ebenfalls auf einem waagrechten untersten Schnitt (geneigt lag eine Kante davon unter dem Boden).${spur === was ? "" : ` Der Stab der unteren östlichen Fruchttriebe endet bei ${String(spur).replace(".", ",")} m statt ${String(was).replace(".", ",")} m, dort, wo die Kronenmasse endet, die die Triebe verbirgt; die Triebe selbst liegen unter dem kleinsten Merkmal und gehören nicht zum Körper.`}`,
});
for (const d of [50, 100, 200, 500]) asset.volumes[String(d)].decisions.push({
  en: "Trunk bark: the region states 8.57 m², the bark surface of butt, buttress roots, stem and fork of the 1:50 body (before: an estimate of 7.22 m²).",
  de: "Stammrinde: die Region nennt 8,57 m², die Rindenfläche von Stammfuß, Wurzelanläufen, Stamm und Gabel des Körpers von 1:50 (zuvor: eine Schätzung von 7,22 m²).",
});
write(process.argv[2]!, doc, indent);
console.log("olive-tree", JSON.stringify(moved), "marks", JSON.stringify(marks), "butt lift", lift, "spur", was, "->", spur);
const after = worldOf(asset, 200).worlds;
const tip = after.find((w) => w.id === "fruit-e1-1")!;
console.log("check gap fruit-e1-1", Math.min(...after.filter((w) => !w.id.startsWith("fruit")).map((o) => meshGap(tip, o).gap)).toFixed(5));

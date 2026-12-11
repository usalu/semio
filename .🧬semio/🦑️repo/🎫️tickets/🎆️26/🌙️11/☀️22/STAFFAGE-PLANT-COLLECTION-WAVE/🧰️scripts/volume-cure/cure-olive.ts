/** 🫒 Olive tree. (1) Trunk bark: the region stated 7.22 m², the 1:50 body carries 8.57 m² (butt, buttress roots, stem and fork); the region now states the surface of the finest body. (2) 1:200: the swollen butt hovered 44 mm over the ground on a translation while its drawing and its member stood on the ground; the butt now stands on the ground with a plinth section and no translation. (3) 1:200: the member of the lower east fruiting shoots ran past the crown mass that hides the shoots; it ends where that mass ends (length given, default 0.72 = unchanged). (4) 1:50, 1:100, 1:200: olive clusters that hung free of the foliage (up to 26 mm) are moved along the shortest way until they touch the lobe or shoot that carries them. Usage: bun cure-olive.ts <out json> [spur length]
 * @see ./lib.ts */
import { catalogFile, dot, len, meshGap, mul, pointsOf, r5, read, sub, worldOf, write, type Json, type V3 } from "./lib.ts";

const { doc, indent } = read(catalogFile("olive-tree"));
const asset = doc.asset;
const spur = Number(process.argv[3] ?? 0.72);
(asset.thermal.regions as Json[]).find((r) => r.id === "trunk-bark")!.areaM2 = 8.57;
const v200 = asset.volumes["200"];
const butt = (v200.body as Json[]).find((s) => s.id === "root-plate")!;
const lift = butt.transform.translation[0] as number;
butt.sections = [{ ...butt.sections[0] }, ...(butt.sections as Json[]).map((s) => ({ ...s, at: [r5(s.at[0] + lift), s.at[1], s.at[2]] }))];
delete butt.transform;
const member = (v200.structure as Json[]).find((s) => s.id === "member-spur-e1")!;
const was = member.sections.at(-1).at[0] as number;
member.sections.at(-1).at[0] = spur;
const moved: Record<string, { count: number; most: number }> = {};
for (const d of [50, 100, 200]) {
  const worlds = worldOf(asset, d).worlds;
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
    moved[d]!.count++;
    moved[d]!.most = Math.max(moved[d]!.most, len(delta));
  }
}
const mm = (x: number): string => (x * 1000).toFixed(0);
for (const d of [50, 100, 200]) {
  const m = moved[d]!;
  if (m.count === 0) continue;
  asset.volumes[String(d)].decisions.push({
    en: `Olive clusters at 1:${d}: ${m.count} clusters hung free of the foliage; each is moved along the shortest way, at most ${mm(m.most)} mm, until it touches the lobe or shoot that carries it, so the body is one object. The drawing keeps its fruit marks, the shift is below its line width.`,
    de: `Olivenbüschel in 1:${d}: ${m.count} Büschel hingen frei neben dem Laub; jedes ist auf dem kürzesten Weg, höchstens ${mm(m.most)} mm, verschoben, bis es die Laubmasse oder den Trieb berührt, der es trägt, der Körper ist damit ein Objekt. Die Zeichnung behält ihre Fruchtmarken, die Verschiebung liegt unter ihrer Strichbreite.`,
  });
}
v200.decisions.push({
  en: `Butt at 1:200: the swollen butt stands on the ground with a plinth of ${mm(lift)} mm under its former sections and carries no translation, as its drawing and its member always stood.${spur === was ? "" : ` The member of the lower east fruiting shoots ends at ${spur} m instead of ${was} m, where the crown mass that hides the shoots ends; the shoots themselves are below the smallest feature and not part of the body.`}`,
  de: `Stammfuß in 1:200: der verdickte Stammfuß steht mit einem Sockel von ${mm(lift)} mm unter seinen bisherigen Schnitten auf dem Boden und trägt keine Verschiebung mehr, so wie seine Zeichnung und sein Stab immer standen.${spur === was ? "" : ` Der Stab der unteren östlichen Fruchttriebe endet bei ${String(spur).replace(".", ",")} m statt ${String(was).replace(".", ",")} m, dort, wo die Kronenmasse endet, die die Triebe verbirgt; die Triebe selbst liegen unter dem kleinsten Merkmal und gehören nicht zum Körper.`}`,
});
for (const d of [50, 100, 200, 500]) asset.volumes[String(d)].decisions.push({
  en: "Trunk bark: the region states 8.57 m², the bark surface of butt, buttress roots, stem and fork of the 1:50 body (before: an estimate of 7.22 m²).",
  de: "Stammrinde: die Region nennt 8,57 m², die Rindenfläche von Stammfuß, Wurzelanläufen, Stamm und Gabel des Körpers von 1:50 (zuvor: eine Schätzung von 7,22 m²).",
});
write(process.argv[2]!, doc, indent);
console.log("olive-tree", JSON.stringify(moved), "butt lift", lift, "spur", was, "->", spur);
const after = worldOf(asset, 200).worlds;
const tip = after.find((w) => w.id === "fruit-e1-1")!;
console.log("check gap fruit-e1-1", Math.min(...after.filter((w) => !w.id.startsWith("fruit")).map((o) => meshGap(tip, o).gap)).toFixed(5));

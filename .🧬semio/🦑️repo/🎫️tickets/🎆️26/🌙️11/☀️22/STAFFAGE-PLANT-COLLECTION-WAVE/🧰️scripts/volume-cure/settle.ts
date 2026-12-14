/** 🧲 Joins a body mass that hangs free to what carries it without moving its outline on the far side: the half of the mass that faces its nearest neighbour is drawn out towards that neighbour (each vertex by its share of the way across the mass) until the two touch; the far half, and with it the height and the outline of the tree, stay. The mass is then stated in the coordinates of its bone, without a transform. Usage: bun settle.ts <slug> --scale <d> --ids <a,b> --out <json> [--in <json>] [--towards <id>: join to this solid instead of the nearest one, for a mass whose nearest neighbours are its own lobes] [--widen: instead, keep the height of the mass and widen it about its centre until it touches] [--draw <shape id>: in every view the settled mass is drawn from its solid, a `body` shape beside the named shape with its bone, tone, material and layer, so the drawing follows the mass]
 * @see ./lib.ts */
import { polyhedronFault } from "../../../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { add, catalogFile, dot, len, meshGap, mul, pointsOf, r5, read, sub, toLocal, worldOf, write, type Json, type V3 } from "./lib.ts";

const args = process.argv.slice(2);
const flag = (name: string): string | undefined => (args.includes(name) ? args[args.indexOf(name) + 1] : undefined);
const slug = args[0]!;
const { doc, indent } = read(flag("--in") ?? catalogFile(slug));
const asset = doc.asset;
const d = Number(flag("--scale"));
const towards = flag("--towards");
for (const id of flag("--ids")!.split(",")) {
  const solid = (asset.volumes[String(d)].body as Json[]).find((s) => s.id === id)!;
  if (args.includes("--widen")) {
    const { worlds, frames } = worldOf(asset, d);
    const self = worlds.find((w) => w.id === id)!;
    const points = pointsOf(self);
    const c = [0, 1, 2].map((k) => (Math.min(...points.map((p) => p[k]!)) + Math.max(...points.map((p) => p[k]!))) / 2);
    const near = worlds.filter((o) => o.id !== id).map((o) => ({ o, g: meshGap(self, o).gap })).sort((a, b) => a.g - b.g).slice(0, 12).map((x) => x.o);
    const wide = (f: number): V3[] => points.map((p) => [c[0]! + (p[0] - c[0]!) * f, p[1], c[2]! + (p[2] - c[2]!) * f]);
    let f = 1, to = "";
    for (; f < 3; f += 0.01) {
      const probe = { ...self, positions: Float64Array.from(wide(f).flat()) } as typeof self;
      const hit = near.map((o) => ({ id: o.id, g: meshGap(probe, o).gap })).sort((a, b) => a.g - b.g)[0]!;
      to = hit.id;
      if (hit.g < 0.002) break;
    }
    f = Math.round((f + 0.02) * 100) / 100;
    solid.vertices = wide(f).map((p) => toLocal(frames[self.bone!]!, p).map(r5));
    delete solid.transform;
    if (polyhedronFault(solid.vertices, solid.triangles) !== null) throw new Error(`${id} is no valid polyhedron after widening`);
    const half = (k: number, g: number): string => (((Math.max(...points.map((p) => p[k]!)) - Math.min(...points.map((p) => p[k]!))) / 2) * g).toFixed(2);
    asset.volumes[String(d)].decisions.push({
      en: `Mass "${id}" at 1:${d}: it hung free inside the ring of masses around it; it keeps its height and is ${f} times as wide (half widths ${half(0, f)} m and ${half(2, f)} m, before ${half(0, 1)} m and ${half(2, 1)} m), a flat cap that reaches "${to}" and closes the crown at the top.`,
      de: `Masse "${id}" in 1:${d}: sie hing frei im Ring der Massen um sie; sie behält ihre Höhe und ist ${String(f).replace(".", ",")}-mal so breit (halbe Breiten ${half(0, f).replace(".", ",")} m und ${half(2, f).replace(".", ",")} m, zuvor ${half(0, 1).replace(".", ",")} m und ${half(2, 1).replace(".", ",")} m), eine flache Kappe, die "${to}" erreicht und die Krone oben schließt.`,
    });
    console.log(`${slug} 1:${d} ${id}: widened ${f} towards ${to}`);
    continue;
  }
  let total = 0, to = "";
  for (let round = 0; round < 8; round++) {
    const { worlds, frames } = worldOf(asset, d);
    const self = worlds.find((w) => w.id === id)!;
    let best = { gap: Infinity, a: [0, 0, 0] as V3, b: [0, 0, 0] as V3 };
    for (const other of worlds) { if (other.id === id || (towards !== undefined && other.id !== towards)) continue; const g = meshGap(self, other); if (g.gap < best.gap) { best = g; to = other.id; } }
    if (best.gap < 2e-4) break;
    const way = sub(best.b, best.a);
    const dir = mul(way, 1 / best.gap);
    const points = pointsOf(self);
    const along = points.map((p) => dot(p, dir));
    const [lo, hi] = [Math.min(...along), Math.max(...along)];
    const mid = (lo + hi) / 2;
    const reach = (dot(best.a, dir) - mid) / (hi - mid);
    const pull = (best.gap + 0.0005) / Math.max(reach, 0.2);
    const frame = frames[self.bone!]!;
    solid.vertices = points.map((p, i) => toLocal(frame, add(p, mul(dir, pull * Math.max(0, (along[i]! - mid) / (hi - mid))))).map(r5));
    delete solid.transform;
    total += pull;
    if (polyhedronFault(solid.vertices, solid.triangles) !== null) throw new Error(`${id} is no valid polyhedron after settling`);
  }
  const mm = (total * 1000).toFixed(0);
  asset.volumes[String(d)].decisions.push({
    en: `Mass "${id}" at 1:${d}: it hung free of the rest of the body; its half that faces "${to}" is drawn out by at most ${mm} mm until the two touch, its far half and with it the outline and the height of the tree stay as they were.`,
    de: `Masse "${id}" in 1:${d}: sie hing frei neben dem übrigen Körper; ihre Hälfte, die "${to}" zugewandt ist, ist um höchstens ${mm} mm ausgezogen, bis sich beide berühren, ihre abgewandte Hälfte und damit Umriss und Höhe des Baums bleiben, wie sie waren.`,
  });
  console.log(`${slug} 1:${d} ${id}: drawn out ${mm} mm towards ${to}`);
}
const like = flag("--draw");
if (like !== undefined)
  for (const id of flag("--ids")!.split(","))
    for (const shapes of Object.values(asset.representations[String(d)].geometry as Record<string, Json[]>)) {
      const at = shapes.findIndex((s) => s.id === like);
      const { id: _id, kind: _kind, sections: _sections, d: _d, points: _points, ...rest } = shapes[at]!;
      shapes.splice(at + 1, 0, { id: `${id}-mass`, kind: "body", ...rest, of: [id] });
    }
write(flag("--out")!, doc, indent);

/** 🍒 Rowan, 1:500: the ten crown masses were the bounding ellipsoids of the 1:200 foliage of their bones and together held 138.7 m³, more than the 1:200 crown dilated by a feature (130.9 m³). Each mass is drawn in about its own centre by the factor given (default 0.965, a twentieth of a metre on the widest mass), and the drawing shows each mass as the projection of its solid. Usage: bun cure-rowan.ts <out json> [factor]
 * @see ./lib.ts */
import { polyhedronFault } from "../../../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { catalogFile, r5, read, write, type Json, type V3 } from "./lib.ts";

const { doc, indent } = read(catalogFile("rowan"));
const factor = Number(process.argv[3] ?? 0.965);
const volume = doc.asset.volumes["500"];
const crown = (volume.body as Json[]).filter((s) => s.id.startsWith("crown-"));
for (const s of crown) {
  const c = [0, 1, 2].map((k) => (s.vertices as V3[]).reduce((t, p) => t + p[k]!, 0) / s.vertices.length);
  s.vertices = (s.vertices as V3[]).map((p) => p.map((x, k) => r5(c[k]! + (x - c[k]!) * factor)));
  if (polyhedronFault(s.vertices, s.triangles) !== null) throw new Error(`${s.id} is no valid polyhedron`);
}
const ids = new Set(crown.map((s) => s.id));
for (const shapes of Object.values(doc.asset.representations["500"].geometry as Record<string, Json[]>))
  shapes.forEach((s, at) => {
    if (!ids.has(s.id)) return;
    const { kind: _k, points: _p, d: _d, closed: _c, ...rest } = s;
    shapes[at] = { kind: "body", ...rest, of: [s.id] };
  });
volume.decisions.push({
  en: `Crown volume at 1:500: the ten crown masses are drawn in about their own centres to ${factor} of the reach of their foliage, at most 0.07 m and less than the smallest feature of this scale (75 mm), so that the crown holds the volume of the 1:200 foliage and not that of its bounding ellipsoids; the drawing shows each mass as the projection of its solid.`,
  de: `Kronenvolumen in 1:500: die zehn Kronenmassen sind um ihre eigenen Mittelpunkte auf ${String(factor).replace(".", ",")} der Reichweite ihres Laubs eingezogen, höchstens 0,07 m und weniger als das kleinste Merkmal dieses Maßstabs (75 mm), damit die Krone das Volumen des Laubs von 1:200 fasst und nicht das seiner Hüllellipsoide; die Zeichnung zeigt jede Masse als Projektion ihres Körpers.`,
});
write(process.argv[2]!, doc, indent);
console.log("rowan crown masses", crown.length, "factor", factor, "widest half extent", Math.max(...crown.flatMap((s) => [0, 1, 2].map((k) => (Math.max(...s.vertices.map((p: V3) => p[k]!)) - Math.min(...s.vertices.map((p: V3) => p[k]!))) / 2))).toFixed(3));

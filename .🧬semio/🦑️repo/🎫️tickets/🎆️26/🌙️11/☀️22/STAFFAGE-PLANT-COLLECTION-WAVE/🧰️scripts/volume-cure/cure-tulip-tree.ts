/** 🌷 Tulip tree, 1:500: the inner crown had a window at 21 to 27 m through which the leader showed, where 1:200 carries its fourth shade mass. The upper shade core of 1:500 (shade-3) becomes the long core its decision names: its lower half stays, its upper half is drawn out to 26.7 m (the top of the fourth shade mass of 1:200), and the drawing shows it as the projection of that solid. Usage: bun cure-tulip-tree.ts <out json>
 * @see ./lib.ts */
import { polyhedronFault } from "../../../../../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
import { catalogFile, r5, read, write, type Json, type V3 } from "./lib.ts";

const { doc, indent } = read(catalogFile("tulip-tree"));
const volume = doc.asset.volumes["500"];
const core = (volume.body as Json[]).find((s) => s.id === "shade-3")!;
const half = Math.max(...(core.vertices as V3[]).map((p) => p[1]));
const top = 6.9;
core.vertices = (core.vertices as V3[]).map((p) => [p[0], p[1] > 0 ? r5((p[1] * top) / half) : p[1], p[2]]);
if (polyhedronFault(core.vertices, core.triangles) !== null) throw new Error("shade-3 is no valid polyhedron");
for (const shapes of Object.values(doc.asset.representations["500"].geometry as Record<string, Json[]>)) {
  const at = shapes.findIndex((s) => s.id === "shade-3");
  const { kind: _k, d: _d, ...rest } = shapes[at]!;
  shapes[at] = { kind: "body", ...rest, of: ["shade-3"] };
}
volume.decisions.push({
  en: "Long shade core at 1:500: the upper shade mass (shade-3) keeps its lower half of 3.56 m and is drawn out upwards to 6.9 m, so it ends at 26.7 m where the fourth shade mass of 1:200 ends; the inner crown is closed at every scale and the leader no longer shows through a window at 21 to 27 m. The drawing shows this mass as the projection of the solid.",
  de: "Langer Schattenkern in 1:500: die obere Schattenmasse (shade-3) behält ihre untere Hälfte von 3,56 m und ist nach oben auf 6,9 m ausgezogen, sie endet damit auf 26,7 m, wo die vierte Schattenmasse von 1:200 endet; die innere Krone ist in jedem Maßstab geschlossen, und der Leittrieb scheint nicht mehr durch ein Fenster auf 21 bis 27 m. Die Zeichnung zeigt diese Masse als Projektion des Körpers.",
});
write(process.argv[2]!, doc, indent);
console.log("tulip-tree shade-3 half height", half, "->", top);

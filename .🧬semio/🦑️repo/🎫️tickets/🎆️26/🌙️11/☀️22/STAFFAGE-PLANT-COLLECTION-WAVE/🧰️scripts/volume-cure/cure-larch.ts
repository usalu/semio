/** 🌲 European larch at 1:500: the body kept one stem solid that ends 4.9 m up, because eleven crown solids of revolution hid the rest of the stem. A crown typified from the masses of 1:200 no longer hides it: the masses would hang free in the air and the tree would end below its top. The scale therefore takes the wood of 1:200 as it is (the four stem solids and the leader, each at least one smallest feature of 75 mm thick at its thickest section), their thermal references instead of the stem reference and the bark capsule inside the crown, and their outlines in the three views. Run before typify.ts. Usage: bun cure-larch.ts --out <json> [--in <json>]
 * @see ./typify.ts */
import { catalogFile, read, write, type Json } from "./lib.ts";

const args = process.argv.slice(2);
const flag = (name: string): string | undefined => (args.includes(name) ? args[args.indexOf(name) + 1] : undefined);
const { doc, indent } = read(flag("--in") ?? catalogFile("european-larch"));
const asset = doc.asset as Json;
const [fine, coarse] = [asset.volumes["200"], asset.volumes["500"]];
const WOOD = ["stem-1", "stem-2", "stem-3", "stem-4", "leader"];
const copy = (x: Json): Json => JSON.parse(JSON.stringify(x));
const wood = WOOD.map((id) => copy((fine.body as Json[]).find((s) => s.id === id)!));
const thinnest = Math.min(...wood.map((s) => 2 * Math.max(...(s.profile as number[][]).map((p) => p[1]!))));
if (thinnest < 0.075) throw new Error(`a wood solid of 1:200 is ${thinnest} m thick at its thickest section, below the smallest feature of 1:500`);
const at = (coarse.body as Json[]).findIndex((s) => s.id === "stem");
coarse.body.splice(at, 1, ...wood);
const refs = WOOD.map((id) => copy((fine.thermal as Json[]).find((t) => t.of === id)!));
coarse.thermal = [...refs, ...(coarse.thermal as Json[]).filter((t) => t.of !== "stem" && t.id !== "bark-upper-core")];
for (const [view, shapes] of Object.entries(asset.representations["500"].geometry as Record<string, Json[]>)) {
  const stem = shapes.findIndex((s) => s.id === "stem");
  const drawn = WOOD.map((id) => copy((asset.representations["200"].geometry[view] as Json[]).find((s) => s.id === id)!));
  shapes.splice(stem, 1, ...drawn.map((s) => ({ ...s, z: shapes[stem]!.z })));
}
coarse.decisions.push({
  en: `Wood at 1:500: the body kept one stem solid that ended 4.9 m up under crown solids that hid the rest; under a crown of single masses the stem is whole: the four stem solids and the leader of 1:200 as they are (the leader ${Math.round(thinnest * 1000)} mm thick at its foot, above the smallest feature of 75 mm), by thermal reference instead of a bark capsule inside the crown, and drawn with their outlines of 1:200.`,
  de: `Holz in 1:500: der Körper führte einen Stammkörper, der in 4,9 m Höhe unter Kronenkörpern endete, die den Rest verbargen; unter einer Krone aus einzelnen Massen ist der Stamm ganz: die vier Stammkörper und der Leittrieb von 1:200, wie sie sind (der Leittrieb am Fuß ${Math.round(thinnest * 1000)} mm dick, über dem kleinsten Merkmal von 75 mm), als thermische Referenz statt einer Rindenkapsel in der Krone und mit ihren Umrissen von 1:200 gezeichnet.`,
});
write(flag("--out")!, doc, indent);
console.log(`european-larch 1:500: wood of 1:200 taken (${WOOD.join(", ")}), thinnest ${Math.round(thinnest * 1000)} mm at its thickest section; body ${coarse.body.length} solids, thermal ${coarse.thermal.length}`);

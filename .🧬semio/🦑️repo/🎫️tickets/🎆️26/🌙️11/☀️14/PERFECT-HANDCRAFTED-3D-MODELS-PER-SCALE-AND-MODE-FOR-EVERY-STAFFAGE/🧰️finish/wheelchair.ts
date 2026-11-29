/** ♿️ The margin of `wheelchair-user`, drawn from its body: wheelchair.ts --out <file>.
 * - 1:50, all three views: each rear hub was one disc of 29 mm radius over its whole width, so front and plan drew a block of 58 mm where the body has a 30 mm barrel between two spoke flanges (15.0 mm of 15 allowed). The hub is now four discs on the wheel axle, the lengths of the body's profile: end cap (12 mm radius, the 9 to 14 mm cone and cap merged), outer flange (29 mm, 4 mm wide), barrel (15 mm), inner flange (29 mm, with the 1 mm neck merged).
 * - 1:100, side and front elevation: the footplate was drawn 11.4 mm thick, 4.8 mm short of the 16.25 mm box of the body, which left a slit of 1.3 mm to the footrest loop that the body does not have (30.0 mm of 30 allowed). It is now drawn at the thickness of the box.
 * The decision texts of both scales say so. Idempotent. */
import { parseArgs } from "node:util";
import { readDoc, writeDoc } from "../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️matrix/MR/lib.ts";

const { values } = parseArgs({ options: { out: { type: "string" } } });
const read = readDoc("wheelchair-user");
const asset = read.doc.asset;
const r5 = (n: number): number => Math.round(n * 1e5) / 1e5;
const fine = asset.representations["50"];
for (const view of ["elevation", "front", "plan"]) {
  const shapes = fine.geometry[view] as any[];
  for (const side of ["r", "l"]) {
    const at = shapes.findIndex((s) => s.id === `rear-hub-${side}`);
    if (at < 0) continue;
    const hub = shapes[at];
    const [outer, inner] = [hub.solid.z0 as number, hub.solid.z1 as number];
    const sign = Math.sign(outer);
    const disc = (name: string, radius: number, from: number, to: number, order: number) => ({ ...hub, id: `rear-hub-${side}-${name}`, z: r5(hub.z + order * 0.0001), points: (hub.points as number[][]).map(([x, y]) => [r5((x! * radius) / 0.029), r5((y! * radius) / 0.029)]), solid: { ...hub.solid, z0: Math.min(sign * from, sign * to), z1: Math.max(sign * from, sign * to) } });
    if (Math.abs(outer) !== 0.316 && Math.abs(inner) !== 0.316) throw new Error(`rear-hub-${side} of ${view} is not the disc this tool replaces`);
    shapes.splice(at, 1, disc("cap", 0.012, 0.316, 0.3, 0), disc("flange-outer", 0.029, 0.3, 0.296, 1), disc("barrel", 0.015, 0.296, 0.252, 2), disc("flange-inner", 0.029, 0.252, 0.247, 3));
  }
}
const note = (decisions: any, key: string, en: string, de: string): void => {
  if (!decisions[key].en.includes(en)) decisions[key] = { en: `${decisions[key].en} ${en}`, de: `${decisions[key].de} ${de}` };
};
note(fine.decisions, "merged", "Each rear hub is drawn as the lengths of its body: end cap, outer spoke flange, barrel and inner spoke flange; the cone of the end cap and the 1 mm neck at the axle receiver are merged into them.", "Jede Hinterradnabe ist in den Längen ihres Körpers gezeichnet: Endkappe, äußerer Speichenflansch, Nabenkörper und innerer Speichenflansch; der Konus der Endkappe und der 1 mm lange Hals an der Achsaufnahme sind darin aufgenommen.");
const coarse = asset.representations["100"];
const plate = (view: string) => (coarse.geometry[view] as any[]).find((s) => s.id === "footplate");
plate("elevation").points = [[0.4924, -0.2165], [0.7126, -0.2165], [0.715, -0.2141], [0.715, -0.2027], [0.7126, -0.2003], [0.4924, -0.2003], [0.49, -0.2027], [0.49, -0.2141]];
plate("front").points = [[-0.1626, 0.0885], [0.1626, 0.0885], [0.165, 0.0909], [0.165, 0.1023], [0.1626, 0.1047], [-0.1626, 0.1047], [-0.165, 0.1023], [-0.165, 0.0909]];
note(coarse.decisions, "retained", "The footplate is drawn at the full 16 mm of its box, so it meets the footrest loop as the body does.", "Die Fußplatte ist in den vollen 16 mm ihres Kastens gezeichnet, sodass sie wie im Körper an den Fußstützenbügel anschließt.");
console.log(writeDoc(read, values.out) ? `written ${values.out}` : "unchanged");

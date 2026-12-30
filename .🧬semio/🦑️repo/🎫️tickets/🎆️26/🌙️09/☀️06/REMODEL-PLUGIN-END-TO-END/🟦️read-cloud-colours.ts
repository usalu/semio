/** 🔎️ Reads the dumped point cloud exports with three.js's PLY loader and a plain LAS 1.2 record walk, and compares every colour with the fixture: `bun 🟦️read-cloud-colours.ts <dump folder> <fixture>`. */
import { readFileSync } from "node:fs";
import { PLYLoader } from "three/examples/jsm/loaders/PLYLoader.js";

const [folder, fixturePath] = process.argv.slice(2) as [string, string];
const fixture = JSON.parse(readFileSync(fixturePath, "utf8")) as { readonly colours: number[][] };
const bytes = (name: string) => new Uint8Array(readFileSync(`${folder}/${name}`)).buffer;
const attribute = new PLYLoader().parse(bytes("remodeling-points.ply")).getAttribute("color");
const linear = (value: number) => (value <= 0.0031308 ? value * 12.92 : 1.055 * value ** (1 / 2.4) - 0.055);
const ply = Array.from({ length: attribute.count }, (_, at) => [attribute.getX(at), attribute.getY(at), attribute.getZ(at)].map((value) => Math.round(linear(value) * 255)));
const las = new DataView(bytes("remodeling-points.las"));
const [start, size, count] = [las.getUint32(96, true), las.getUint16(105, true), las.getUint32(107, true)];
const records = Array.from({ length: count }, (_, at) => [0, 1, 2].map((channel) => las.getUint16(start + at * size + 20 + channel * 2, true) / 257));
for (const [name, colours] of [["ply", ply], ["las", records]] as const) {
  if (JSON.stringify(colours) !== JSON.stringify(fixture.colours)) throw new Error(`${name}: ${JSON.stringify(colours)} differs from ${JSON.stringify(fixture.colours)}`);
  console.log(`${name}: ${colours.length} colours match`);
}

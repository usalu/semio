import { readFile } from "node:fs/promises";
import vector from "./ifc-large-preview.json";

/** 🧱 Repeats actual tessellated geometry with distinct IFC beam and placement identities. */
export async function makeIfcLargePreviewFixture(): Promise<Buffer> {
  const source = await readFile(vector.fixture, "utf8");
  const records = [];
  for (let index = 1; index < vector.occurrences; index++) {
    const id = 100 + index * 4;
    const x = (index % vector.columns) * vector.spacingMetres;
    const y = Math.floor(index / vector.columns) * vector.spacingMetres;
    records.push(
      `#${id}= IFCBEAM('0LARGE0000000000${String(index).padStart(6, "0")}',$,'Repeated beam ${index}',$,$,#${id + 1},#45,$,$);`,
      `#${id + 1}= IFCLOCALPLACEMENT(#31,#${id + 2});`,
      `#${id + 2}= IFCAXIS2PLACEMENT3D(#${id + 3},#10,#8);`,
      `#${id + 3}= IFCCARTESIANPOINT((${x.toFixed(2)},${y.toFixed(2)},0.));`,
    );
  }
  const tail = source.lastIndexOf("ENDSEC;");
  return Buffer.from(source.slice(0, tail) + records.join("\n") + "\n" + source.slice(tail));
}

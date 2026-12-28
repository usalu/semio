import { readFile } from "node:fs/promises";
import vector from "./ifc-entity-search.json";

/** 🧰 Add IFC groups without affecting the original geometry. */
export async function makeEntitySearchFixture(path: string): Promise<Buffer> {
  const source = await readFile(path, "utf8");
  const groups = Array.from({ length: vector.count }, (_, index) => {
    const suffix = String(index).padStart(3, "0");
    return `#${vector.firstAddedId + index}= IFCGROUP('0ENTITYSEARCH000000${suffix}',$,'Fixture group ${suffix}',$,$);`;
  });
  const tail = source.lastIndexOf("ENDSEC;");
  return Buffer.from(source.slice(0, tail) + groups.join("\n") + "\n" + source.slice(tail));
}

/** 🧪 PW-04 candidate: assembles one species of the street-tree kit WITHOUT writing the catalog: `bun cand04.ts <id>` -> `T/🗑️generated/PW-04/<id>/🔣️.json`; check it with `r3-validate.ts --file`. @see ./tree-asset.ts */
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { assetOf } from "./tree-asset.ts";

const id = process.argv[2]!;
const species = (await import(`./${id}.ts`)).default;
const { doc, row } = assetOf(species);
const out = join(import.meta.dir, "../../🗑️generated/PW-04", id, "🔣️.json");
mkdirSync(dirname(out), { recursive: true });
writeFileSync(out, `${JSON.stringify(doc)}\n`);
writeFileSync(join(dirname(out), "row.json"), `${JSON.stringify(row, null, 2)}\n`);
console.log("wrote", out);

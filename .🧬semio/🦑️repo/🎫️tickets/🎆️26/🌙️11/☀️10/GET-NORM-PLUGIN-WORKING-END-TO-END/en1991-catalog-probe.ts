import { readFileSync } from "node:fs";
import { mutationCatalogProblems, mutationManifestProblems } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/📦️packages/🟦️typescript/🟦️.ts";
const owner = process.argv[2]!;
const d = JSON.parse(readFileSync(`${owner}/🔮️oracles/🔣️.json`, "utf8"));
const o = owner.replace(/\/🔮️oracles.*/, "");
for (const c of d.mutationCatalogs ?? []) console.log("catalog", c.id, mutationCatalogProblems(c, o).slice(0, 8));
for (const m of d.mutationManifests ?? []) console.log("manifest", m.mutations.length, (mutationManifestProblems as any)(m, o).slice(0, 8));

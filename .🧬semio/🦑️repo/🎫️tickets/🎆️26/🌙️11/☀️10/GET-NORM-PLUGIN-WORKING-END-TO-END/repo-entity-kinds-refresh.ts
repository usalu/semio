import { mkdirSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";
import { readEntityCatalog } from "../../../../../../../🧰️framework/🔨️modules/🧬️schema/📦️packages/🟦️typescript/🏷️entity-kinds/📥️source/🟦️.ts";
import { repoEntityKindTarget } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/⌨️cli/🏷️entity-kinds/📽️projection/🟦️.ts";
const root = process.argv[2]!;
const target = repoEntityKindTarget(root, readEntityCatalog(root));
mkdirSync(dirname(target.path), { recursive: true });
writeFileSync(target.path, target.content);
console.log("wrote " + target.path);

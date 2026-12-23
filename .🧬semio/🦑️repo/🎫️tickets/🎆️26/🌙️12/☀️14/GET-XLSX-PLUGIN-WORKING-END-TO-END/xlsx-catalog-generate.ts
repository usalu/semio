/** 🗂️ Generates the plugin catalog of the served copy from that copy's own sources, so that declarations changed by the stage are in it. Usage: `bun xlsx-catalog-generate.ts root` */
import { readFileSync } from "node:fs";
import { join } from "node:path";

const root = process.argv[2]!;
const { GenerateScript } = await import(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📽️projection/🟦️.ts"));
const { specificCatalogPublicationV1 } = await import(join(root, "✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🟦️.ts"));
const self = { repoRoot: root, publication: specificCatalogPublicationV1((path: string) => readFileSync(join(root, path), "utf8")) };
(GenerateScript.prototype.run as (this: unknown, argv: string[]) => void).call(self, []);
console.log("catalog generated");

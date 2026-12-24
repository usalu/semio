/** 📇️ Generates the plugin catalog of the checkout in the current folder from its own descriptors and prints what it holds. Usage: `bun lowpoly-catalog.ts` */
import { readFileSync } from "node:fs";
import { join } from "node:path";

const repoRoot = process.cwd();
const { GenerateScript } = await import(join(repoRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📽️projection/🟦️.ts"));
const { specificCatalogPublicationV1 } = await import(join(repoRoot, "✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🟦️.ts"));
const publication = specificCatalogPublicationV1((path: string) => readFileSync(join(repoRoot, path), "utf8"));
await (GenerateScript.prototype.run as (this: unknown, args: string[]) => unknown).call({ repoRoot, publication }, []);
const plugins = JSON.parse(readFileSync(join(repoRoot, "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🔌️plugins.json"), "utf8")) as { pluginId: string }[];
console.log(`catalog holds ${plugins.map(plugin => plugin.pluginId).join(", ") || "nothing"}`);

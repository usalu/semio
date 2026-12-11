/** 🔭️ Prints the playground catalog providers a workspace declares and their publication output roots. */
import { readFileSync, lstatSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
const workspace = process.argv[2]!;
const lib = join(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
const { readBuildOwnerRegistryV1 } = await import(join(lib, "🏗️build/📋️build-owners/🟦️.ts")).catch(() => ({} as any));
const registry = JSON.parse(readFileSync(join(workspace, "📋️build-owners.json"), "utf8"));
console.log("providers declared", registry.catalogProviders.length);
for (const p of registry.catalogProviders) { const m = await import(pathToFileURL(join(workspace, p.sourcePath)).href); console.log(p.sourcePath, Object.keys(m)); for (const v of Object.values(m) as any[]) if (v && typeof v === "object" && v.publication) console.log("outputRoot", v.publication.outputRoot); }
void readBuildOwnerRegistryV1; void lstatSync;

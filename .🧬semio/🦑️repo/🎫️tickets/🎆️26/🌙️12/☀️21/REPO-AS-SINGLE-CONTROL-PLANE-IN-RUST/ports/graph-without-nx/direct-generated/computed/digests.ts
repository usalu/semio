/** 🔏️ Writes the site digests of the declared loaders. Usage: bun digests.ts <workspace> */
import { readFileSync, writeFileSync } from "node:fs";
import { basename, join } from "node:path";
import { computedSites, sourceText } from "./module";

const file = join(import.meta.dirname, "declarations.json"), declarations = JSON.parse(readFileSync(file, "utf8"));
for (const [loader, declaration] of Object.entries<any>(declarations)) {
  const sites = computedSites(sourceText(join(process.argv[2]!, loader)), basename(loader));
  const count = Array.isArray(declaration.sites) ? declaration.sites.length : declaration.sites;
  if (sites.length !== count) console.log("count differs", loader, sites.length, count);
  declaration.sites = sites.map((site) => site.digest);
}
writeFileSync(file, `${JSON.stringify(declarations, null, 1)}\n`);

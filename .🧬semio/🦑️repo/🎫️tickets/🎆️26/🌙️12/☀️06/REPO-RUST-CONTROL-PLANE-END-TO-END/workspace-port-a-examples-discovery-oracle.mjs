import { writeFileSync } from "node:fs";
const library = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/";
const { discoverPackages } = await import(library + "🔍️discovery/🔭️repository-scan/🟦️.ts");
const root = process.argv[2];
const packages = discoverPackages(root).map((p) => ({ ownerRel: p.ownerRel, lang: p.lang, target: p.target ?? null, packageRel: p.packageRel, manifestPath: p.manifestPath, role: p.role, id: p.id, area: p.area }));
writeFileSync(process.argv[3], JSON.stringify(packages));
console.log("packages", packages.length);

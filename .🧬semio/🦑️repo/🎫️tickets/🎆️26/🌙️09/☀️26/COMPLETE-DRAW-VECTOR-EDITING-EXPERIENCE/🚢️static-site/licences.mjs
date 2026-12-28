/** ⚖️ Red when a package that is in the site has no notice in its LICENSES.txt. Usage: node licences.mjs <site> <packages.json> */
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

const [site, list] = process.argv.slice(2);
if (!list || !existsSync(list)) {
  console.log(`[licences] FAIL no list of what is in this site (${list ?? "none given"}): the notices cannot be proven`);
  process.exit(1);
}
const sections = new Map(readFileSync(join(site, "LICENSES.txt"), "utf8").split(/^==== /mu).slice(1).map(part => [part.slice(0, part.indexOf(" ====")), part.slice(part.indexOf("\n") + 1).trim()]));
const bare = JSON.parse(readFileSync(list, "utf8")).filter(one => (sections.get(one.title)?.length ?? 0) < 100);
for (const one of bare.slice(0, 60)) console.log(`[licences] FAIL no notice: ${one.kind} ${one.title} (${one.licence})`);
console.log(`[licences] ${bare.length ? "FAIL" : "pass"}: ${bare.length} of ${JSON.parse(readFileSync(list, "utf8")).length} packages without a notice`);
process.exit(bare.length ? 1 : 0);

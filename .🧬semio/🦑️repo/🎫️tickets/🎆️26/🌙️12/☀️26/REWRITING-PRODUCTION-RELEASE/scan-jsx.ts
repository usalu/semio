import { readdirSync, readFileSync } from "node:fs";
import { resolve, join } from "node:path";
const modulePath = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧭️sites/🟦️.ts");
const { closureLiteralSitesV1 } = await import(modulePath);
let count = 0, failures = 0;
function walk(dir: string) {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    if (entry.isDirectory()) { if (!/tests|fixtures|node_modules/.test(entry.name)) walk(join(dir, entry.name)); }
    else if (/\.(tsx|jsx)$/.test(entry.name)) {
      const path = join(dir, entry.name); count++;
      try { closureLiteralSitesV1(path, readFileSync(path, "utf8")); }
      catch (error) { failures++; console.log(path, String(error)); }
    }
  }
}
for (const path of process.argv.slice(2)) walk(path);
console.log(JSON.stringify({ count, failures }));
if (failures) process.exitCode = 1;

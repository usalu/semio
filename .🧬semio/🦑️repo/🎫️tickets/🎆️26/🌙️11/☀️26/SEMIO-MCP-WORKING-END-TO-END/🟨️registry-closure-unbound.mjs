import { readFileSync } from "node:fs";
import { dirname, relative, resolve } from "node:path";
import { registryStaticImports } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/📇️registry-catalog-inputs/🟦️.ts";
import { loadTaxonomy } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🔐️taxonomy-authority/🟦️.ts";
const root = "/Users/ueli/Documents/semio";
const tax = loadTaxonomy();
const auth = tax.generatorContracts["plugin-registry"].inputDiscovery;
const seen = new Map(), unbound = new Map();
const visit = (p, from) => {
  if (seen.has(p)) return; seen.set(p, from);
  let src; try { src = readFileSync(resolve(root, p), "utf8"); } catch (e) { console.log("UNREADABLE", p, "from", from); return; }
  if (p.endsWith(".json")) return;
  for (const s of registryStaticImports(src, p)) {
    if (s.startsWith("node:") || s.startsWith("bun:")) continue;
    if (s.startsWith(".")) { visit(relative(root, resolve(root, dirname(p), s)).replaceAll("\\", "/"), p); continue; }
    const b = auth.workspaceImports[s];
    if (!b) { if (!unbound.has(s)) unbound.set(s, []); unbound.get(s).push(p); continue; }
    visit(b.entryPath, p);
  }
};
for (const e of auth.implementationEntryPaths) visit(e);
console.log(seen.size, "files");
for (const [s, ps] of unbound) console.log("UNBOUND", s, "\n  " + ps.join("\n  "));

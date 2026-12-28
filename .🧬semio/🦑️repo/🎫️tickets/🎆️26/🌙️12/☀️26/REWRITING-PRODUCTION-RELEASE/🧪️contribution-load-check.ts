import { readFile } from "node:fs/promises";
import { dirname, relative, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";
const root = process.cwd();
const moduleAt = (path: string) => import(pathToFileURL(resolve(root, path)).href);
const { loadDevContribution, resolveDevContributionFile } = await moduleAt("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧩️contribution/📥️loading/🟦️.ts");
const { validateJsonSchemaSubset } = await moduleAt("🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts");
const schema = JSON.parse(await readFile(resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧬️schema/🔣️.json"), "utf8"));
const refs = new Set<string>();
for (const name of ["🚀️playgrounds.json", "🎠️playgrounds.json"]) {
 const rows = JSON.parse(await readFile(resolve(root, "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated", name), "utf8"));
 for (const row of rows) if (row.devContribution) refs.add(row.devContribution);
}
const errors: unknown[] = []; let sites = 0, assets = 0;
for (const ref of refs) {
 try {
  const contribution = loadDevContribution(root, { devContribution: ref });
  if (!contribution) throw Error("Missing contribution");
  if (contribution.site) {
   const siteFile = resolveDevContributionFile(root, contribution.site, contribution.ownerRoot);
   const site = JSON.parse(await readFile(siteFile, "utf8"));
   const problems = validateJsonSchemaSubset(schema, site);
   if (problems.length) errors.push({ ref, site: contribution.site, problems });
   sites++;
   for (const asset of [site.icon, ...site.editors.map((editor: { picture: string }) => editor.picture)]) {
    resolveDevContributionFile(root, relative(root, resolve(dirname(siteFile), asset)).split(sep).join("/"), contribution.ownerRoot); assets++;
   }
  }
 } catch (error) { errors.push({ ref, error: String(error) }); }
}
console.log(JSON.stringify({ contributions: refs.size, sites, assets, errors }, null, 2));
if (errors.length) process.exitCode = 1;

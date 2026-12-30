import { mkdir, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { publishSiteV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧪️tests/🔣️.json" with { type: "json" };
const root = join(import.meta.dir, "🗑️generated/site-budget-inventory");
await rm(root, { recursive: true, force: true });
const tree = async (dir: string, rows: Record<string,string>) => { for (const [path, content] of Object.entries(rows)) { const file = join(dir, path); await mkdir(dirname(file), { recursive: true }); await writeFile(file, content); } };
for (const local of [false, true]) {
  const base = join(root, String(local)), build = join(base, "build"), data = join(base, "data"), destination = join(base, "destination");
  await tree(build, fixture.build);
  await tree(data, Object.fromEntries(fixture.pictures.map(name => [name, `<svg xmlns="http://www.w3.org/2000/svg" data-name="${name}"/>`])));
  await tree(destination, fixture.destination);
  const site = { ...fixture.site, budgetBytes: 1000000, ...(local ? { staticLocalStorage: true } : {}) };
  const result = await publishSiteV1({ buildOutput: build, siteRoot: data, destination, site });
  const files = result.files.map(({ path, bytes }) => ({ path, bytes })).sort((a,b) => b.bytes - a.bytes);
  console.log(JSON.stringify({ local, fixtureBudget: fixture.site.budgetBytes, bytes: files.reduce((n,f) => n + f.bytes,0), files }));
}

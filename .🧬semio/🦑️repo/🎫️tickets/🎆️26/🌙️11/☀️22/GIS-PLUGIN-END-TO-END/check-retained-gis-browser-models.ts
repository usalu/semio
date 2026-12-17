import { readFileSync } from "node:fs";
import { basename, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [owner, directory, ...modelKeys] = process.argv.slice(2);
const { readComponentSourceVerdictV1 } = await import(pathToFileURL(resolve(owner)).href);
const roots = ["🌍️gis", "🗄️stdio"].map(name => join(directory, "modules", name));
for (const key of modelKeys) {
  const model = join(directory, "component-models", key);
  const head = JSON.parse(readFileSync(join(model, "head.json"), "utf8"));
  roots.push(join(model, head.generation));
}
for (const root of roots) {
  const verdict = readComponentSourceVerdictV1(root, process.cwd());
  console.log(JSON.stringify({ publication: basename(root), kind: verdict.kind, reason: verdict.reason, changedCount: verdict.changedCount, firstChanged: verdict.changed?.[0]?.path }));
}

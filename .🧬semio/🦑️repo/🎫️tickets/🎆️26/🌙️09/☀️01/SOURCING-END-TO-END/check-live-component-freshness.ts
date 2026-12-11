import { resolve } from "node:path";
import { readFileSync } from "node:fs";

const root = process.cwd();
const policy = JSON.parse(readFileSync(resolve(root, "✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🔣️.json"), "utf8"));
process.env.SEMIO_PLUGIN_CATALOG ??= resolve(root, policy.outputRoot);
const activation = resolve(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation");
const { stagedComponentFacts } = await import(resolve(activation, "🔍️freshness/🟦️.ts"));
const { preparedComponentVerdict } = await import(resolve(activation, "🟦️.ts"));
const modules = resolve(process.argv[2] ?? ".cache/b/p/m/browser/prototype/modules");
const ids = ["sourcing", "sourcing-module-beams", "sourcing-module-slabs", "sourcing-module-windows"];
const verdicts = ids.map(id => preparedComponentVerdict(stagedComponentFacts(modules, id, root), {}));
console.log(JSON.stringify({ sourceRoot: root, moduleRoot: modules, verdicts }, null, 2));
if (verdicts.some(row => row.kind !== "prepared")) process.exitCode = 1;

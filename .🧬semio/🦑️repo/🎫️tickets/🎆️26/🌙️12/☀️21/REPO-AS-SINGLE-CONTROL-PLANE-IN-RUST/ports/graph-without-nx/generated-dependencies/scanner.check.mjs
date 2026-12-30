// 📥️ The TypeScript half of `scanner.json`: the live command scope (`run`), the whole scope (`all`) and the URL references name exactly the recorded specifiers and paths.
// usage: node scanner.check.mjs <tree> [scanner.json]
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const tree = resolve(process.argv[2]), file = process.argv[3] ?? join(dirname(fileURLToPath(import.meta.url)), "scanner.json");
const live = await import(pathToFileURL(join(tree, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📥️inference/🟨️.mjs")).href);
const set = (list) => JSON.stringify([...new Set(list)].sort()), { cases, urls } = JSON.parse(readFileSync(file, "utf8"));
let failed = 0;
for (const { name, source, run, all } of cases) {
  for (const [scope, want, got] of [["run", run, live.runtimeModuleSourceImports("/w/a.ts", source)], ["all", all, live.moduleSourceImports("/w/a.ts", source)]]) {
    if (set(want) !== set(got)) { failed++; console.log(`${name} (${scope}): recorded ${set(want)}, TypeScript ${set(got)}`); }
  }
}
for (const { name, source, paths } of urls) {
  const got = live.commandUrlReferences("/w/a.ts", source);
  if (set(paths) !== set(got)) { failed++; console.log(`${name} (urls): recorded ${set(paths)}, TypeScript ${set(got)}`); }
}
console.log(`${cases.length + urls.length} cases, ${failed} differences`);
process.exitCode = failed ? 1 : 0;

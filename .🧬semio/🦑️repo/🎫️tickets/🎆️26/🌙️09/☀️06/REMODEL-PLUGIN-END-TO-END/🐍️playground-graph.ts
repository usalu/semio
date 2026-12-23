/** 🧷️ Bundles the playground's browser graph (in memory) to list every unresolved module and missing export. Usage: bun <this file> [copy] [entry…] */
import { join, resolve, relative } from "node:path";
import { existsSync, readFileSync } from "node:fs";

const root = resolve(process.argv[2] ?? `${process.env.HOME}/.rb/pg`);
const dev = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev");
const entries = process.argv.slice(3).map(entry => resolve(root, entry));
const config = readFileSync(join(dev, "🏗️builder/🌐️vite/🟦️.ts"), "utf8");
const aliases = [...config.matchAll(/find: \/\^(.+?)\$\/u, replacement: path\.resolve\(repoRoot, "\.\/(.+?)"\)/gu)].map(([, name, target]) => [name!.replaceAll("\\/", "/"), join(root, target!)] as const);
const result = await Bun.build({
  entrypoints: entries.length ? entries : [join(dev, "🟦️.ts")],
  target: "browser",
  external: ["virtual:*", "node:*", "*.css", "*.wasm", "*?url", "*?raw", "*?worker", "*?inline"],
  throw: false,
  plugins: [{ name: "playground-aliases", setup(build) {
    build.onResolve({ filter: /^@semio-tech\// }, args => {
      const hit = aliases.find(([name]) => name === args.path);
      if (!hit) return undefined;
      return existsSync(hit[1]) && !/\/typescript$/u.test(hit[1]) ? { path: hit[1] } : undefined;
    });
  } }],
});
const seen = new Set<string>();
for (const log of result.logs) {
  const text = `${log.message}  @ ${log.position ? relative(root, log.position.file) + ":" + log.position.line : ""}`;
  if (!seen.has(text)) { seen.add(text); console.log(text); }
}
console.log(`success ${result.success} problems ${seen.size}`);

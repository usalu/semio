import { existsSync, readFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";

/** 🔗️ `browser/exports.ts` with the XLSX browser entry added: every import reachable from it that names no export or no file. Usage: bun exports.ts <tree> */
const root = resolve(process.argv[2]!), { build, transform } = await import(join(root, "node_modules/esbuild/lib/main.js"));
const page = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️.html");
const scripts = [...readFileSync(page, "utf8").matchAll(/<script[^>]+src="([^"]+)"/g)].map(match => match[1]!);
const shell = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🟦️.tsx");
const entry = join(root, "✏️s/🧑‍💻dev/🎭️variants/📕️stdio-xlsx/🚀️entry/🟦️.ts");
const seen = new Set<string>(), queue = [entry, shell, join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts"), ...scripts.map(src => resolve(dirname(page), src.startsWith("/") ? "." + src : src))].filter(existsSync);
const found = new Set<string>(), unresolved = new Set<string>();
const files = new Set<string>();
while (queue.length) {
  const batch = queue.splice(0).filter(path => !seen.has(path));
  if (!batch.length) break;
  for (const path of batch) seen.add(path);
  const result = await build({
    entryPoints: batch, absWorkingDir: root, bundle: true, write: false, metafile: true, format: "esm", platform: "browser", outdir: "/nowhere", logLevel: "silent", logLimit: 0, treeShaking: false, jsx: "automatic", conditions: ["development", "module", "browser"], define: { "import.meta.env": "{}" }, supported: { "top-level-await": true },
    plugins: [{ name: "sources", setup(host: any) {
      host.onResolve({ filter: /.*/ }, async (args: any) => {
        if (args.pluginData?.seen || args.kind === "entry-point") return;
        if (/\?/.test(args.path) || /\.(css|wasm|svg|png|woff2?|ttf|bin|glb|md)$/.test(args.path) || /^(virtual:|node:|bun:|\0)/.test(args.path)) return { path: args.path, external: true };
        const answer = await host.resolve(args.path, { resolveDir: args.resolveDir, importer: args.importer, kind: args.kind, pluginData: { seen: true } });
        if (!answer.errors.length) return answer.path.includes("/node_modules/") ? { path: args.path, external: true } : answer;
        unresolved.add(`UNRESOLVED ${args.path} <- ${relative(root, args.importer)}`);
        return { path: args.path, external: true };
      });
      host.onLoad({ filter: /\.tsx?$/ }, async (args: any) => {
        files.add(args.path);
        for (const match of readFileSync(args.path, "utf8").matchAll(/new URL\(\s*["'](\.{1,2}\/[^"']+\.tsx?)["']/g)) {
          const next = join(dirname(args.path), match[1]!);
          if (existsSync(next) && !next.includes("🧪️tests")) queue.push(next);
        }
        const source = await transform(readFileSync(args.path, "utf8"), { loader: args.path.endsWith("x") ? "tsx" : "ts", jsx: "automatic", target: "esnext", sourcefile: args.path, supported: { "top-level-await": true } });
        return { contents: source.code, loader: "js", resolveDir: dirname(args.path) };
      });
    } }],
  }).catch((error: any) => error);
  for (const error of [...(result.errors ?? []), ...(result.warnings ?? []).filter((warning: any) => warning.id === "import-is-undefined")]) found.add(`${error.text} <- ${error.location?.file ?? "?"}:${error.location?.line ?? 0}`);
  if (!result.metafile && !(result.errors ?? []).length) throw result;
}
for (const line of [...found].sort()) console.log(line);
for (const line of [...unresolved].sort()) console.log(line);
console.log(`${files.size} files, ${seen.size} entries, ${found.size} faults, ${unresolved.size} unresolved`);
process.exit(found.size || unresolved.size ? 1 : 0);

/** 🧪️ Bundles the Layout playground's browser entry (with `--build`: its build code) in memory (nothing written) and reports every unresolved import and missing named export; wasm, generated files and virtual modules are listed, not built: node site-dry.mjs */
import * as esbuild from "esbuild";
import { existsSync, readFileSync } from "node:fs";
import path from "node:path";

const root = "/Users/ueli/Documents/semio";
const build = process.argv.includes("--build");
const variant = "✏️s/🧑‍💻dev/🎭️variants/📏️layout", dev = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev";
const queue = (build ? [`${variant}/🏗️builder/🌐️vite/🟦️.ts`, `${dev}/📦️packages/🟦️typescript/📜️script.ts`, `${dev}/🌐️site/📜️script.ts`, `${dev}/🚚️distribution/🌐️static-site/🟦️.ts`] : [`${variant}/🚀️entry/🟦️.ts`]).map((p) => path.join(root, p));
const seen = new Set(queue), inputs = new Set(), errors = new Map(), absent = new Map(), virtual = new Map();
const note = (map, key, importer) => map.set(key, map.get(key) ?? path.relative(root, importer));
const generated = (p) => /🤖️generated|\.cache\/|\.wasm$|\/pkg\//.test(p);
const probe = {
  name: "probe",
  setup(build) {
    build.onResolve({ filter: /.*/ }, async (args) => {
      if (args.pluginData === "inner") return;
      if (args.path.startsWith("node:")) return { path: args.path, external: true };
      if (/^(virtual:|@semio-tech\/playground-session|https?:|data:)/.test(args.path) || args.path.startsWith("/")  && !existsSync(args.path)) { note(virtual, args.path, args.importer); return { path: args.path, namespace: "stub" }; }
      const [bare, query] = args.path.split("?");
      const found = await build.resolve(bare, { importer: args.importer, resolveDir: args.resolveDir, kind: args.kind, namespace: args.namespace, pluginData: "inner" });
      const target = found.path || (bare.startsWith(".") ? path.resolve(args.resolveDir, bare) : bare);
      if (found.errors.length || !existsSync(target) || /\.wasm$|\/pkg\//.test(target)) { note(generated(target) ? virtual : absent, path.relative(root, target), args.importer); return { path: target, namespace: "stub" }; }
      if (/\/node_modules\/|^\/.*\/\.cache\/[^/]*\/(?:.*\/)?node_modules\//.test(target) || (!bare.startsWith(".") && !target.startsWith(path.join(root, "🧰️framework")) && !target.startsWith(path.join(root, "✏️s")))) return { path: target, external: true };
      if (query) { if (/worker/.test(query) && !seen.has(found.path)) seen.add(found.path), queue.push(found.path); return { path: found.path, namespace: "stub" }; }
      return found;
    });
    build.onLoad({ filter: /.*/, namespace: "stub" }, () => ({ contents: "module.exports = {}", loader: "js" }));
    build.onLoad({ filter: /\.(ts|tsx|mts)$/ }, (args) => {
      const text = readFileSync(args.path, "utf8");
      for (const [, target] of text.matchAll(/new URL\(\s*["'](\.[^"']+\.(?:ts|tsx|js|mjs))["'],\s*import\.meta\.url/g)) {
        const full = path.resolve(path.dirname(args.path), target);
        if (!existsSync(full)) note(generated(full) ? virtual : absent, path.relative(root, full), args.path); else if (!seen.has(full)) seen.add(full), queue.push(full);
      }
      return { contents: text, loader: args.path.endsWith(".tsx") ? "tsx" : "ts" };
    });
  },
};
while (queue.length) {
  const entry = queue.shift();
  try {
    const result = await esbuild.build({ entryPoints: [entry], bundle: true, write: false, metafile: true, format: "esm", platform: build ? "node" : "browser", jsx: "automatic", logLevel: "silent", absWorkingDir: root, outdir: "out", nodePaths: [path.join(root, "node_modules")], plugins: [probe], external: ["node:*", "fs", "path", "url", "crypto", "os", "child_process", "util", "stream", "module", "worker_threads"], loader: Object.fromEntries([".css", ".svg", ".png", ".jpg", ".woff", ".woff2", ".ttf", ".wgsl", ".glsl", ".txt", ".md"].map((e) => [e, "empty"])) });
    for (const key of Object.keys(result.metafile.inputs)) inputs.add(key);
  } catch (failure) {
    for (const e of failure.errors ?? [{ text: String(failure) }]) errors.set(`${e.location?.file}:${e.location?.line} ${e.text}`, path.relative(root, entry));
  }
}
console.log(`${seen.size} entries, ${inputs.size} modules bundled`);
console.log(`\n## errors ${errors.size}`); for (const [k] of errors) console.log(k);
console.log(`\n## absent ${absent.size}`); for (const [k, v] of absent) console.log(k, "<-", v);
console.log(`\n## generated or virtual ${virtual.size}`); for (const [k, v] of virtual) console.log(k, "<-", v);

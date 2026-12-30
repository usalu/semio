/** 🧪️ What the start page's static imports weigh: an esbuild bundle of the site entry, lazy imports split off, sizes per folder. `node site-closure-size.mjs` */
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { existsSync, readFileSync } from "node:fs";
import { gzipSync } from "node:zlib";
const root = resolve(new URL(".", import.meta.url).pathname.split("/").map(decodeURIComponent).join("/"), "../../../../../../..");
const esbuild = createRequire(join(root, "package.json"))("esbuild");
const capture = process.env.SITE_CAPTURE ?? "/Users/ueli/.l/3f08/c/f58975f9e9af";
const overlay = process.env.SITE_OVERLAY;
const redirect = (path) => { const patched = overlay && path.startsWith(`${capture}/`) ? join(overlay, path.slice(capture.length + 1)) : null; return patched && existsSync(patched) ? patched : path; };
const source = (path) => join(path.startsWith("🏢️") ? root : capture, path);
const R = "🧰️framework/🔨️modules/🖱️ui";
const alias = {
  "@semio-tech/ui-react/runtime": `${R}/🎯️targets/⚛️react/🎠️runtime/🟦️.ts`,
  "@semio-tech/ui-react": `${R}/🎯️targets/⚛️react/📦️packages/🟦️typescript/🟦️.tsx`,
  "@semio-tech/framework": "🧰️framework/📦️packages/🟦️typescript/🟦️.ts",
};
const result = await esbuild.build({
  absWorkingDir: root, entryPoints: [source("🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/🟦️.tsx")], bundle: true, splitting: true, format: "esm", minify: true, metafile: true, write: false, outdir: join(root, ".cache/unused"), jsx: "automatic", logLevel: "silent", nodePaths: [join(root, "node_modules")], external: ["node:*", "playwright*", "fsevents"],
  define: { "import.meta.vitest": "undefined" }, loader: { ".css": "empty", ".svg": "text", ".png": "empty", ".wasm": "empty" },
  plugins: [{ name: "alias", setup(build) { if (overlay) build.onLoad({ filter: /\.tsx?$/ }, ({ path }) => { const patched = redirect(path); return patched === path ? undefined : { contents: readFileSync(patched, "utf8"), loader: path.endsWith("x") ? "tsx" : "ts", resolveDir: [join(path, ".."), join(path, "../..")].find((folder) => existsSync(folder)) }; }); build.onResolve({ filter: /^@semio-tech\/(ui-react|framework)(\/runtime)?$/ }, ({ path }) => (alias[path] ? { path: source(alias[path]) } : undefined)); build.onResolve({ filter: /-wasm$|flow-core|-rs(\/.*)?$/ }, ({ path }) => ({ path, external: true })); build.onResolve({ filter: /^\.\.?\// }, ({ path, resolveDir, importer }) => { const target = resolve(importer ? join(importer, "..") : resolveDir, path); const local = target.startsWith(`${root}/`) && !target.startsWith(`${root}/🏢️`) && !target.startsWith(`${root}/node_modules`) ? join(capture, target.slice(root.length + 1)) : null; const found = local ?? (target.startsWith(`${capture}/`) ? target : null); if (!found) return undefined; const hit = [found, `${found}.ts`, `${found}.tsx`].find((candidate) => existsSync(redirect(candidate))); return hit ? { path: hit } : undefined; }); build.onResolve({ filter: /[?#]/ }, ({ path }) => ({ path, external: true })); } }],
});
const outputs = result.metafile.outputs;
const entry = Object.keys(outputs).find((name) => outputs[name].entryPoint?.endsWith("procedural-site/🟦️.tsx"));
const closure = new Set([entry]);
for (const name of closure) for (const imported of outputs[name].imports) if (imported.kind === "import-statement" && outputs[imported.path]) closure.add(imported.path);
const folders = new Map();
let total = 0, zipped = 0;
for (const name of closure) {
  total += outputs[name].bytes;
  zipped += gzipSync(result.outputFiles.find((file) => file.path === resolve(root, name)).contents).length;
  for (const [input, { bytesInOutput }] of Object.entries(outputs[name].inputs)) {
    const key = input.startsWith("node_modules/") ? input.split("/").slice(0, 3).join("/") : input.split("/").slice(0, -1).join("/").slice(-90);
    folders.set(key, (folders.get(key) ?? 0) + bytesInOutput);
  }
}
console.log("start closure", total, "gzip", zipped);
for (const [key, bytes] of [...folders].sort((a, b) => b[1] - a[1]).slice(0, 25)) console.log(bytes, key);

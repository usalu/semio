/** 🪞️ Lists the imports of the draw page that name a file which is not there, with the age of each importing file: under an hour it is probably on its
 * way over the sync, over three hours probably forgotten. Reads only. Run from anywhere: bun missing-imports.mjs <repository> [entry]. Files the page loads by
 * address (workers, the wasm module) are not followed. */
const root = `${process.argv[2].replace(/\/$/, "")}/`;
const esbuild = await import(root + "node_modules/esbuild/lib/main.js");
const { existsSync, statSync } = await import("node:fs");
const path = await import("node:path");
const { builtinModules } = await import("node:module");
const F = root + "🧰️framework/";
const ui = F + "🔨️modules/🖱️ui/";
const R = F + "🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/";
const alias = {
  "@semio-tech/ui-react/test": ui + "🎯️targets/⚛️react/🖌️render/🟦️.ts",
  "@semio-tech/ui-react/runtime": ui + "🎯️targets/⚛️react/🎠️runtime/🟦️.ts",
  "@semio-tech/ui-react": ui + "🎯️targets/⚛️react/📦️packages/🟦️typescript/🟦️.tsx",
  "@semio-tech/assets": F + "🔨️modules/🖼️assets/📦️packages/🟦️typescript/🟦️.ts",
  "@semio-tech/framework": F + "📦️packages/🟦️typescript/🟦️.ts",
  "@semio-tech/framework-os": F + "🛍️products/💻️os/📦️packages/🟦️typescript/🟦️.ts",
  "@semio-tech/framework-renderer-react": R + "🎯️targets/⚛️react/📦️packages/🟦️typescript/🟦️.tsx",
};
const ENTRIES = [
  "✏️s/🧑‍💻dev/🎭️variants/🖍️draw/🚀️entry/🟦️.ts",
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/📦️packages/🟦️typescript/🟦️.tsx",
  "🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript/🟦️.tsx",
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🟦️.tsx",
];
const missing = new Map();
const plugin = { name: "scan", setup(build) {
  build.onResolve({ filter: /.*/ }, async (args) => {
    if (args.pluginData === "again") return;
    const spec = args.path.split("?")[0];
    if (builtinModules.includes(args.path) || args.importer.includes("/node_modules/")) return { external: true };
    if (/^(virtual:|\/@|node:|https?:|data:)/.test(args.path) || /\?(url|raw|worker|inline)/.test(args.path) || /\.(css|svg|png|wasm|woff2?|jpg|glsl)$/.test(spec)) return { external: true };
    if (alias[args.path]) return { path: alias[args.path] };
    const found = await build.resolve(args.path, { kind: args.kind, resolveDir: args.resolveDir, importer: args.importer, pluginData: "again" });
    if (found.errors.length === 0) return found.external ? { external: true } : { path: found.path };
    const key = `${args.path}`;
    (missing.get(key) ?? missing.set(key, new Set()).get(key)).add(args.importer.replace(root, ""));
    return { external: true };
  });
} };
await esbuild.build({ entryPoints: process.argv[3] ? [root + process.argv[3]] : ENTRIES.map((entry) => root + entry), bundle: true, write: false, platform: "browser", format: "esm", splitting: true, outdir: "out", logLevel: "silent", jsx: "automatic", metafile: true, plugins: [plugin], loader: { ".json": "json" }, conditions: ["import", "browser", "module"] }).then((r) => console.log("modules read", Object.keys(r.metafile.inputs).length, "Tree read", Object.keys(r.metafile.inputs).some((file) => file.endsWith("Tree/🟦️.tsx")))).catch((e) => console.log("other errors:", e.errors?.slice(0, 12).map((x) => `${x.text.split("/").slice(-3).join("/")} @ ${x.location?.file?.split("/").slice(-4).join("/")}:${x.location?.line}`)));
console.log("unresolved imports:", missing.size);
const age = (file) => (Date.now() - statSync(root + file).mtimeMs) / 3_600_000;
const rows = [...missing].map(([spec, by]) => ({ spec, by: [...by].map((file) => ({ file, hours: age(file), since: statSync(root + file).mtime.toISOString().slice(5, 16) })) }));
for (const row of rows.sort((a, b) => Math.min(...b.by.map((i) => i.hours)) - Math.min(...a.by.map((i) => i.hours)))) {
  const youngest = Math.min(...row.by.map((importer) => importer.hours));
  console.log(`${youngest > 3 ? "FORGOTTEN" : youngest < 1 ? "ARRIVING " : "UNCLEAR  "} ${row.spec}`);
  for (const importer of row.by) console.log(`    ${importer.hours.toFixed(1)} h (${importer.since}) ${importer.file}`);
}

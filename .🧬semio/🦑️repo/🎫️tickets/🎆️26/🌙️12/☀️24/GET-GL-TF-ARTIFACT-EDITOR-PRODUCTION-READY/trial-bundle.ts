/** 🧪️ Bundles the glTF playground entry without writing it, to find missing files and exports before a real build. */
const root = process.argv[2] ?? process.cwd(), entry = `${root}/✏️s/🧑‍💻dev/🎭️variants/🧊️stdio-gltf/🚀️entry/🟦️.ts`;
const result = await Bun.build({
  entrypoints: [entry], target: "browser", throw: false, external: ["virtual:*", "/@*"], define: { "import.meta.env.VITE_SEMIO_PLUGIN": '"stdio-gltf"' },
  loader: { ".svg": "file", ".wasm": "file", ".glsl": "text", ".wgsl": "text", ".woff2": "file", ".png": "file" } as never,
  plugins: [{ name: "vite-queries", setup(build) {
    build.onResolve({ filter: /^virtual:|\.css$|\?(raw|url|worker|sharedworker|inline)/ }, (args) => ({ path: args.path, namespace: "stub" }));
    build.onLoad({ filter: /.*/, namespace: "stub" }, () => ({ contents: "module.exports = new Proxy({ __esModule: true, default: {} }, { get: (t, k) => t[k] ?? {} })", loader: "js" }));
  } }],
});
const seen = new Set<string>();
for (const log of result.logs) { const line = `${log.level} ${log.message} @ ${log.position?.file?.replace(root, "") ?? ""}:${log.position?.line ?? ""}`; if (log.level === "error" && !seen.has(line)) { seen.add(line); console.log(line); } }
console.log(`errors ${seen.size}, output ${result.outputs.length} files, ${Math.round(result.outputs.reduce((sum, file) => sum + file.size, 0) / 1e6)} MB`);

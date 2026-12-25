/** 🌐️ Static build of the CAD editor: the working serve configuration turned into a Pages bundle with plain ASCII output names. */
const root = process.env.BOOT_LIVE_ROOT!;
const { existsSync } = await import("node:fs");
const base = (await import(root + "/✏️s/🧑‍💻dev/🎭️variants/📐️cad/🏗️builder/🌐️vite/🟦️.ts")).default;
const dropped = /freshness|activation|refresh-coherence|agent|local-hub|hub-session|serve-receipt|extension-store|serve-close|react-refresh|vite:react|stream|descriptor-route|service-worker-scope/iu;
const session = process.env.SITE_SESSION!;
const sessions: Record<string, string> = { "virtual:semio-playground-session": "session.ts", "virtual:semio-playground-plugins": "plugins.json", "virtual:semio-playground-variants": "playgrounds.json" };
const missing = new Set<string>();
/** 🕸️ A web engine package the products store no longer holds becomes an empty module, so the bundle links; the stubbed packages are listed. */
const engines = { name: "semio-site-engine-stubs", enforce: "pre" as const, load(id: string) {
  const path = id.split("?")[0]!;
  if (!path.includes("/wasm-packages/") || existsSync(path)) return;
  missing.add(path.slice(path.lastIndexOf("/") + 1));
  return { code: "export default {};", syntheticNamedExports: true };
}, buildEnd() { console.log("[site] stubbed engines: " + ([...missing].join(", ") || "none")); } };
const names = { entryFileNames: "assets/[hash].js", chunkFileNames: "assets/[hash].js", assetFileNames: "assets/[hash][extname]" };

export default async ({ mode }: { mode: string }) => {
  const config: any = await base({ command: "serve", mode });
  const plugins = (await Promise.all(config.plugins.flat(8))).flat(8).filter((plugin: any) => plugin && plugin.apply !== "serve" && !dropped.test(plugin.name ?? ""));
  console.log("[site] plugins: " + plugins.map((plugin: any) => plugin.name).join(", "));
  return {
    ...config,
    plugins: [engines, ...plugins],
    resolve: { ...config.resolve, alias: config.resolve.alias.map((row: any) => typeof row.find === "string" && sessions[row.find] ? { find: row.find, replacement: session + "/" + sessions[row.find] } : row) },
    base: "/",
    server: undefined,
    worker: { ...config.worker, rollupOptions: { output: names } },
    build: { ...config.build, outDir: process.env.SITE_STAGE, emptyOutDir: true, sourcemap: false, minify: "esbuild", reportCompressedSize: false, rollupOptions: { output: names, maxParallelFileOps: 8 } },
    define: { ...config.define, "import.meta.env.VITE_SEMIO_AGENT_BRIDGE_OFFER": JSON.stringify(""), "import.meta.env.VITE_S_HUB_URL": JSON.stringify(""), "import.meta.env.VITE_S_DATA_DIR": JSON.stringify("") },
  };
};

/** 🌐️ Static build of the CAD editor: the working serve configuration turned into a Pages bundle with plain ASCII output names. */
import { readFile } from "node:fs/promises";
import { join } from "node:path";

const root = process.env.BOOT_LIVE_ROOT!;
const { existsSync } = await import("node:fs");

const catalogCapture = process.env.BOOT_CATALOG_CAPTURE;
const capturedCatalog = "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated";
const catalogSources = ["🧩️plugins", "🎮️playgrounds"].map(kind => capturedCatalog + "/" + kind + "/🟦️.ts");
const overlayRoot = process.env.SITE_OVERLAY_ROOT ?? catalogCapture;
const overlayPaths = process.env.SITE_SOURCE_OVERLAY === undefined
  ? catalogCapture ? catalogSources : []
  : process.env.SITE_SOURCE_OVERLAY.split("\n").filter(Boolean);
if (overlayPaths.length && !overlayRoot) throw Error("SITE_SOURCE_OVERLAY needs SITE_OVERLAY_ROOT");
const overlayFiles = new Map(overlayPaths.map(relative => {
  if (relative.split("/").some(part => !part || part === "." || part === "..") || /[\\:]/u.test(relative) || !/\.(?:[cm]?ts|tsx|css)$/u.test(relative)) {
    throw Error("Invalid source overlay: " + relative);
  }
  const original = join(root, relative), replacement = join(overlayRoot!, relative);
  if (!existsSync(original) || !existsSync(replacement)) throw Error("Missing source for overlay: " + relative);
  return [original.replaceAll("\\", "/"), replacement] as const;
}));
const overlaid = new Set<string>();
const overlay = {
  name: "semio-site-source-overlay",
  enforce: "pre" as const,
  load(id: string) {
    const source = overlayFiles.get(id.replaceAll("\\", "/"));
    if (!source) return;
    overlaid.add(source);
    return readFile(source, "utf8");
  },
  buildEnd(error?: Error) {
    if (error) return;
    const omitted = [...overlayFiles.values()].filter(path => !overlaid.has(path));
    if (omitted.length) throw Error("Source overlays were not loaded: " + omitted.join(", "));
  },
};

const base = (await import(root + "/✏️s/🧑‍💻dev/🎭️variants/📐️cad/🏗️builder/🌐️vite/🟦️.ts")).default;
const { bootProgressVitePlugin } = await import(root + "/🧰️framework/🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite/🚥️boot-progress/🟦️.ts");
const dropped = /^static-dir-build\/🧩️extension-modules$|freshness|activation|refresh-coherence|agent|local-hub|hub-session|serve-receipt|extension-store|serve-close|react-refresh|vite:react|stream|descriptor-route|service-worker-scope/iu;
const session = process.env.SITE_SESSION!;
const sessions: Record<string, string> = { "virtual:semio-playground-session": "session.ts", "virtual:semio-playground-plugins": "plugins.json", "virtual:semio-playground-variants": "playgrounds.json" };
/** ✂️ Engines the CAD windows never mount; a use throws an error that names the engine. */
const files: Record<string, string> = { graph: "framework_os_node_graph", "spatial-session": "semio_session" };
const without = (process.env.SITE_WITHOUT ?? "").split(",").filter(Boolean).map(id => files[id] ?? id);
/** 📦️ Packages of other apps' engines, by the same list. */
const packages = (process.env.SITE_WITHOUT_PACKAGES ?? "@semio-tech/flow-core").split(",").filter(Boolean);
const absent = (name: string) => ({ code: `export default new Proxy(function () {}, { get: (_, key) => key === "then" ? undefined : () => { throw Error(${JSON.stringify("This site has no " + name + " engine")}); } });`, syntheticNamedExports: true });
/** 🕸️ Stops the build when a web engine package is missing from the products store, instead of shipping a site without it. */
const engines = { name: "semio-site-engines-required", enforce: "pre" as const, resolveId(id: string) {
  const name = packages.find(name => id === name || id.startsWith(name + "/"));
  return name ? "\0site-without:" + name.slice(name.indexOf("/") + 1) : undefined;
}, load(id: string) {
  if (id.startsWith("\0site-without:")) return absent(id.slice(14));
  const path = id.split("?")[0]!;
  if (path.includes("/wasm-packages/") && without.some(name => path.slice(path.lastIndexOf("/") + 1).startsWith(name))) return path.endsWith(".wasm") ? 'export default "";' : absent(path.slice(path.lastIndexOf("/") + 1));
  if (path.includes("/wasm-packages/") && !existsSync(path)) throw Error("web engine missing: " + path.slice(path.lastIndexOf("/") + 1) + " — run build-engines.sh");
} };
const names = { entryFileNames: "assets/[hash].js", chunkFileNames: "assets/[hash].js", assetFileNames: "assets/[hash][extname]" };

export default async ({ mode }: { mode: string }) => {
  const config: any = await base({ command: "serve", mode });
  const plugins = (await Promise.all(config.plugins.flat(8))).flat(8).filter((plugin: any) => plugin && plugin.apply !== "serve" && !dropped.test(plugin.name ?? ""));
  console.log("[site] plugins: " + plugins.map((plugin: any) => plugin.name).join(", "));
  return {
    ...config,
    plugins: [...(overlayFiles.size ? [overlay] : []), engines, ...plugins, ...(plugins.some((plugin: any) => plugin.name === "semio-boot-progress") ? [] : [bootProgressVitePlugin({ requirements: ["webassembly", "jspi", "workers", "decompression", "secure-context"], ready: "#root [data-ui-node-id]" })])],
    resolve: { ...config.resolve, alias: config.resolve.alias.map((row: any) => typeof row.find === "string" && sessions[row.find] ? { find: row.find, replacement: session + "/" + sessions[row.find] } : row) },
    base: "/",
    server: undefined,
    worker: { ...config.worker, rollupOptions: { output: names } },
    build: { ...config.build, outDir: process.env.SITE_STAGE, emptyOutDir: true, sourcemap: false, minify: process.env.SITE_MINIFY === "0" ? false : "esbuild", reportCompressedSize: false, rollupOptions: { output: names, maxParallelFileOps: 8 } },
    define: { ...config.define, "import.meta.env.VITE_SEMIO_AGENT_BRIDGE_OFFER": JSON.stringify(""), "import.meta.env.VITE_S_HUB_URL": JSON.stringify(""), "import.meta.env.VITE_S_DATA_DIR": JSON.stringify("") },
  };
};

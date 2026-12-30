/** 🧪️ Proof-of-concept Vite config outside the regular builder; runs from `<clone>/poc` with POC_VARIANT, POC_OUT, POC_LIVE, POC_MODULES. */
import { resolve } from "node:path";
const clone = resolve(import.meta.dirname, ".."), live = process.env.POC_LIVE!, here = import.meta.dirname;
const f = `${clone}/🧰️framework`, os = `${f}/🛍️products/💻️os/🔨️modules`;
const tooling = await import(`${f}/🔨️modules/🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript/🛠️build-tooling/🟦️.ts`);
const host = await import(`${f}/🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite/🧰️scene-host/🟦️.ts`);
const assets = await import(`${f}/🔨️modules/🖱️ui/🎨️styling/📦️packages/🟦️typescript/🏗️builder/🌐️vite/🗃️assets/🟦️.ts`);
const omission = await import(`${os}/🧑‍💻dev/⚙️engine/🧭️omission/🟦️.ts`);

const inside = (id: string) => id.startsWith(`${live}/`) && !id.startsWith(`${clone}/`) && !id.includes("/node_modules/") && !id.startsWith(`${live}/.cache/`);
const leaked = new Set<string>();
/** 🧷️ Workspace package links point at the live tree; every such module is taken from the clone instead. */
const fromClone = {
  name: "poc-from-clone",
  enforce: "pre" as const,
  async resolveId(this: any, source: string, importer: string | undefined, options: any) {
    const found = await this.resolve(source, importer, { ...options, skipSelf: true });
    return found && inside(found.id) ? { ...found, id: clone + found.id.slice(live.length) } : null;
  },
  load(id: string) { if (inside(id)) leaked.add(id.slice(live.length)); return null; },
  buildEnd() { if (leaked.size) throw new Error(`Live modules in the bundle: ${[...leaked].slice(0, 20).join(" ")}`); },
};
const omitted = ["flow"] as const;
const engine = (name: string) => `${here}/engines/${name}.js`;
const source = (path: string) => `${f}/${path}`;

export default {
  root: here,
  base: "./",
  cacheDir: `${clone}/../vite-cache`,
  publicDir: `${here}/public`,
  assetsInclude: ["**/*.wasm"],
  worker: { format: "es" as const, plugins: () => [fromClone, omission.omittedEnginesVitePluginV1(omitted)] },
  resolve: {
    preserveSymlinks: false,
    alias: [
      { find: /^@semio-tech\/framework-surface-rs$/u, replacement: engine("framework_surface") },
      { find: /^@semio-tech\/framework-editor-rs$/u, replacement: engine("framework_editor") },
      { find: /^@semio-tech\/framework-os-node-graph-rs\/framework_os_node_graph\.js$/u, replacement: engine("framework_os_node_graph") },
      ...host.playgroundSceneHostResolveAliases(clone),
      { find: /^@semio-tech\/ui-react\/runtime$/u, replacement: source("🔨️modules/🖱️ui/🎯️targets/⚛️react/🎠️runtime/🟦️.ts") },
      { find: /^@semio-tech\/ui-react$/u, replacement: source("🔨️modules/🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript/🟦️.tsx") },
      { find: /^@semio-tech\/assets$/u, replacement: source("🔨️modules/🖼️assets/📦️packages/🟦️typescript/🟦️.ts") },
      { find: /^@semio-tech\/ui-styling$/u, replacement: source("🔨️modules/🖱️ui/🎨️styling/📦️packages/🟦️typescript") },
      { find: /^@semio-tech\/canvas-react-renderer$/u, replacement: source("🔨️modules/🖼️canvas/🎨️react-renderer/📦️packages/🟦️typescript/🟦️.tsx") },
      { find: /^@semio-tech\/infinite-world-r3f$/u, replacement: source("🔨️modules/♾️infinite/🌍️world/🎨️r3f/📦️packages/🟦️typescript/🟦️.tsx") },
      { find: /^@semio-tech\/framework-renderer-react$/u, replacement: source("🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/📦️packages/🟦️typescript/🟦️.tsx") },
      { find: /^@semio-tech\/framework$/u, replacement: source("📦️packages/🟦️typescript/🟦️.ts") },
      { find: /^@semio-tech\/framework-os$/u, replacement: source("🛍️products/💻️os/📦️packages/🟦️typescript/🟦️.ts") },
    ],
    dedupe: ["react", "react-dom", "three", "@react-three/fiber", "@react-three/drei"],
  },
  define: {
    "import.meta.vitest": "undefined",
    "import.meta.env.VITE_SEMIO_PLUGIN": JSON.stringify(process.env.POC_VARIANT),
    "import.meta.env.VITE_SEMIO_RENDERER": JSON.stringify("react"),
    "import.meta.env.VITE_SEMIO_BRAND": JSON.stringify(""),
    "import.meta.env.VITE_SEMIO_DEFAULT_EXAMPLE": JSON.stringify("demo"),
    "import.meta.env.VITE_S_HUB_URL": JSON.stringify(""),
    "import.meta.env.VITE_S_DATA_DIR": JSON.stringify(""),
    "import.meta.env.VITE_SEMIO_AGENT_BRIDGE_OFFER": JSON.stringify(""),
    "import.meta.env.VITE_SEMIO_WITHOUT_FLOW": JSON.stringify("1"),
    "import.meta.env.SEMIO_SITE_KEEPS_DOCUMENTS": "true",
  },
  build: { outDir: process.env.POC_OUT, emptyOutDir: true, sourcemap: false, minify: "esbuild" as const, target: "esnext", reportCompressedSize: false, modulePreload: { polyfill: false } },
  plugins: [omission.omittedEnginesVitePluginV1(omitted), fromClone, ...assets.semioReferencedAssetsVitePlugin(clone), tooling.uiReactBuildPlugin(), ...tooling.uiTailwindBuildPlugins()],
};

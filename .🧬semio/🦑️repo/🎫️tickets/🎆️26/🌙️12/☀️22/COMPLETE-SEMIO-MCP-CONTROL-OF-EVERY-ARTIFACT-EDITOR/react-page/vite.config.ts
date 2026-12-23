/** ⚙️ Serves or bundles the page from the coherent source copy. PAGE_CACHE: Vite's cache folder; S_AGENT_BRIDGE_DIR: the folder shared with the gateway. */
import { resolve, join } from "node:path";
const src = process.env.PAGE_SOURCE!;
const load = (path: string) => import(join(src, path));
const os = join(src, "🧰️framework/🛍️products/💻️os");
const owners = await load("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/🏭️build-owners/🟦️.ts");
const { semioAgentBridgeRendezvousVitePlugin } = await load("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🛰️agent-bridge-rendezvous/🟦️.ts");
const exact = (name: string, path: string) => ({ find: new RegExp(`^${name.replace(/[/-]/g, "\\$&")}$`), replacement: resolve(src, path) });
const standIn = join(import.meta.dirname, "stand-in.ts");
const loader = "🔌️PluginRuntime/🧩️module-loader/🟦️.ts";

export default {
  root: import.meta.dirname,
  cacheDir: process.env.PAGE_CACHE,
  plugins: [
    { name: "stand-in-loader", enforce: "pre", transform: (code: string, id: string) => id.split("?")[0]!.normalize("NFC").endsWith(loader.normalize("NFC"))
      ? code.replace("export async function loadPluginModule(", "async function realLoadPluginModule(") + `\nexport { loadPluginModule } from ${JSON.stringify(standIn)};` : undefined },
    semioAgentBridgeRendezvousVitePlugin({ shellKind: "react" }), ...owners.semioAssetsVitePlugin(src), ...owners.uiReactBuildPlugin(), ...owners.uiTailwindBuildPlugins(),
  ],
  resolve: {
    alias: [
      { find: "@page/os", replacement: os }, { find: "@page/hub", replacement: join(src, "🌎️hub") },
      ...owners.playgroundSceneHostResolveAliases(src),
      exact("@semio-tech/ui-react/test", "🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🖌️render/🟦️.ts"),
      exact("@semio-tech/ui-react/runtime", "🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🎠️runtime/🟦️.ts"),
      exact("@semio-tech/ui-react", "🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript/🟦️.tsx"),
      exact("@semio-tech/assets", "🧰️framework/🔨️modules/🖼️assets/📦️packages/🟦️typescript/🟦️.ts"),
      exact("@semio-tech/ui-styling", "🧰️framework/🔨️modules/🖱️ui/🎨️styling/📦️packages/🟦️typescript"),
      exact("@semio-tech/canvas-react-renderer", "🧰️framework/🔨️modules/🖼️canvas/🎨️react-renderer/📦️packages/🟦️typescript/🟦️.tsx"),
      exact("@semio-tech/infinite-world-r3f", "🧰️framework/🔨️modules/♾️infinite/🌍️world/🎨️r3f/📦️packages/🟦️typescript/🟦️.tsx"),
      exact("@semio-tech/framework-renderer-react", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/📦️packages/🟦️typescript/🟦️.tsx"),
      exact("@semio-tech/framework", "🧰️framework/📦️packages/🟦️typescript/🟦️.ts"),
      exact("@semio-tech/framework-os", "🧰️framework/🛍️products/💻️os/📦️packages/🟦️typescript/🟦️.ts"),
    ],
    dedupe: ["react", "react-dom", "three", "@react-three/fiber", "@react-three/drei"],
  },
  optimizeDeps: owners.playgroundSceneHostOptimizeDeps({ exclude: ["@semio-tech/flow-core", "@semio-tech/framework-surface-rs", "@semio-tech/framework-editor-rs", "@semio-tech/framework-os-node-graph-rs", "playwright", "playwright-core", "fsevents"] }),
  worker: { format: "es" }, assetsInclude: ["**/*.wasm"],
  define: { "import.meta.vitest": "undefined", "import.meta.env.VITE_SEMIO_AGENT_BRIDGE_OFFER": '"1"', "import.meta.env.VITE_S_HUB_URL": '""', "import.meta.env.VITE_S_DATA_DIR": '""' },
  build: { minify: false, sourcemap: false, target: "esnext", emptyOutDir: true },
  server: { host: "127.0.0.1", port: 6080, strictPort: true, hmr: false, watch: null, fs: { allow: [src] } },
};

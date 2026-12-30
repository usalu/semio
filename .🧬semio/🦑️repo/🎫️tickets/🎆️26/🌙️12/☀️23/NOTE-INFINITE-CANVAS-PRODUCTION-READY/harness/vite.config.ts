import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";
import { createWorkspaceViteResolveConfig } from "../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite/🟦️.ts";
import { playgroundFlowWasmDevStubPlugin } from "../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite/🪝️playground-stubs/🟦️.ts";

const root = dirname(fileURLToPath(import.meta.url));
const repo = resolve(root, "../../../../../../../..");
const at = (path: string) => resolve(repo, path);
const exact = (name: string) => new RegExp(`^${name}$`, "u");
const tree = (name: string) => new RegExp(`^${name}(?:/.*)?$`, "u");
const stub = at("🧰️framework/🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite/🟦️.ts");
const flow = at("🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm");
const base = createWorkspaceViteResolveConfig(repo, [
  { find: exact("@semio-tech/ui-react"), replacement: at("🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript/🟦️.tsx") },
  { find: exact("@semio-tech/assets"), replacement: at("🧰️framework/🔨️modules/🖼️assets/📦️packages/🟦️typescript/🟦️.ts") },
  { find: exact("@semio-tech/ui-styling"), replacement: at("🧰️framework/🔨️modules/🖱️ui/🎨️styling/📦️packages/🟦️typescript") },
  { find: exact("@semio-tech/framework-os"), replacement: at("🧰️framework/🛍️products/💻️os/📦️packages/🟦️typescript/🟦️.ts") },
  { find: /^@semio-tech\/framework-os-node-graph-rs(?:\/.*)?$/u, replacement: stub },
  { find: tree("@semio-tech/framework-surface-rs"), replacement: stub },
  { find: tree("@semio-tech/framework-editor-rs"), replacement: stub },
  { find: exact("@semio-tech/framework"), replacement: at("🧰️framework/📦️packages/🟦️typescript/🟦️.ts") },
  { find: exact("@semio-tech/canvas-react-renderer"), replacement: at("🧰️framework/🔨️modules/🖼️canvas/🎨️react-renderer/📦️packages/🟦️typescript/🟦️.tsx") },
  { find: exact("@semio-tech/infinite-world-r3f"), replacement: at("🧰️framework/🔨️modules/♾️infinite/🌍️world/🎨️r3f/📦️packages/🟦️typescript/🟦️.tsx") },
  { find: /^@repo\//u, replacement: repo + "/" },
]);

const nodeStub = {
  name: "stand-in-node-stub",
  enforce: "pre" as const,
  resolveId: (id: string) => (id.startsWith("node:") ? "\0stand-in-node" : null),
  load: (id: string) => (id === "\0stand-in-node" ? { code: "const stub = new Proxy(function () {}, { get: (_, key) => (key === Symbol.toPrimitive ? () => '' : key === 'then' ? undefined : stub), apply: () => stub, construct: () => stub }); export default stub;", syntheticNamedExports: true } : null),
};

export default defineConfig({
  root,
  publicDir: false,
  cacheDir: at(".cache/b/p/m/note-canvas-stand-in"),
  plugins: [nodeStub, playgroundFlowWasmDevStubPlugin(repo, { version: 1, kind: "source", browser: resolve(flow, "🌐️browser/🏃️runtime/🟨️.js"), host: resolve(flow, "🖥️host/🏃️runtime/🟨️.js") }), react(), tailwindcss()],
  resolve: base.resolve,
  server: { ...base.server, hmr: false, host: "127.0.0.1" },
  preview: { host: "127.0.0.1" },
  build: { outDir: resolve(root, "../🗑️generated/host/dist"), emptyOutDir: true, target: "esnext", chunkSizeWarningLimit: 20000, minify: process.env.SEMIO_HARNESS_PROFILE !== "1" },
});

import { join, resolve } from "node:path";
import { defineConfig } from "vite";
import tailwind from "@tailwindcss/vite";

const root = import.meta.dirname;
const repo = resolve(root, ...Array(8).fill(".."));
const ui = join(repo, "🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react");

export default defineConfig({
  root,
  configFile: false,
  cacheDir: join(repo, ".cache/procedural-site-harness"),
  plugins: [tailwind()],
  esbuild: { jsx: "automatic" },
  define: { "import.meta.vitest": "undefined" },
  resolve: {
    dedupe: ["react", "react-dom"],
    alias: [
      { find: /^@semio-tech\/ui-react\/runtime$/u, replacement: join(ui, "🎠️runtime/🟦️.ts") },
      { find: /^@semio-tech\/ui-react$/u, replacement: join(ui, "📦️packages/🟦️typescript/🟦️.tsx") },
      { find: /^@semio-tech\/assets$/u, replacement: join(repo, "🧰️framework/🔨️modules/🖼️assets/📦️packages/🟦️typescript/🟦️.ts") },
      { find: /^@semio-tech\/framework$/u, replacement: join(repo, "🧰️framework/📦️packages/🟦️typescript/🟦️.ts") },
    ],
  },
  server: { host: "127.0.0.1", port: 6198, strictPort: true, fs: { allow: [repo] }, watch: null, hmr: false },
});

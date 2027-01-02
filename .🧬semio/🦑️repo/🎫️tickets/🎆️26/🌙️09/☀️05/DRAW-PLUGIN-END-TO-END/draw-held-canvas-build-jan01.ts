/** 🔧️ Bundles the authored shell and Draw keyboard cursor for real-browser verification. */
import { fileURLToPath } from "node:url";
import { defineConfig } from "vite";
import { semioProductionTestBoundaryVitePlugin } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🚧️production-test-boundary/🟦️.ts";
export default defineConfig({
  plugins: [semioProductionTestBoundaryVitePlugin()],
  define: { "process.env.NODE_ENV": JSON.stringify("production") },
  esbuild: { jsx: "automatic" },
  build: {
    lib: { entry: fileURLToPath(new URL("./draw-held-canvas-browser-jan01.tsx", import.meta.url)), formats: ["es"], fileName: () => "held-canvas.js" },
    minify: false,
  },
});

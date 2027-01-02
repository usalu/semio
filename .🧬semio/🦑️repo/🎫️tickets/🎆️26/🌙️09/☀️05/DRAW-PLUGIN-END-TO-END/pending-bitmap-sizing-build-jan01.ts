/** 🔧️ Bundles the authored pending image decoder for browser checks. */
import { resolve } from "node:path";
import { defineConfig } from "vite";
import { semioProductionTestBoundaryVitePlugin } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🚧️production-test-boundary/🟦️.ts";
export default defineConfig({
  plugins: [semioProductionTestBoundaryVitePlugin()],
  build: {
    lib: { entry: resolve('.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/pending-bitmap-sizing-entry-jan01.ts'), formats: ["es"], fileName: () => "pending-picture.js" },
    minify: false,
  },
});

/** 🔧️ Bundles the authored chooser for browser verification. */
import { resolve } from "node:path";
import { defineConfig } from "vite";
import { semioProductionTestBoundaryVitePlugin } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🚧️production-test-boundary/🟦️.ts";

export default defineConfig({
  plugins: [semioProductionTestBoundaryVitePlugin()],
  build: {
    lib: { entry: resolve('.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/picker-activation-entry-jan01.ts'), formats: ["es"], fileName: () => "file-picker.js" },
    minify: false,
  },
});

/** 🔧️ Bundles the authored natural file action with the release test boundary for browser verification. */
import { resolve } from "node:path";
import { defineConfig } from "vite";
import { semioProductionTestBoundaryVitePlugin } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🚧️production-test-boundary/🟦️.ts";

export default defineConfig({
  plugins: [semioProductionTestBoundaryVitePlugin()],
  build: {
    lib: { entry: resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/📚️natural-file-action/🟦️.ts"), formats: ["es"], fileName: () => "natural-action.js" },
    minify: false,
  },
});

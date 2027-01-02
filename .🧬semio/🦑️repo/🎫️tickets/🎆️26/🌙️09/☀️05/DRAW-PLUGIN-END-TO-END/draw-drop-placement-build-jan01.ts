import { resolve } from "node:path";
import { defineConfig } from "vite";
export default defineConfig({
  build: { lib: { entry: resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛬️natural-file-drop/🧩️placement/🟦️.ts"), formats: ["es"], fileName: () => "placement.js" }, minify: false }
});

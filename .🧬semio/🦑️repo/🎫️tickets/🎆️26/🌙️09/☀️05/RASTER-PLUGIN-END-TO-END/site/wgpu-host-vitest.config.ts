import { fileURLToPath } from "node:url";
import { defineConfig } from "vitest/config";

export default defineConfig({
  root: fileURLToPath(new URL("../../../../../../../../", import.meta.url)),
  esbuild: { jsx: "automatic" },
  test: {
    include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🚪️host-io/🧪️tests/svg-picture.test.ts", ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/site/raster-clipboard-mock.test.ts"],
    environment: "jsdom",
    maxWorkers: 1,
  },
});

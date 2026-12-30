import { fileURLToPath } from "node:url";
import { defineConfig } from "vitest/config";

export default defineConfig({
  cacheDir: fileURLToPath(new URL("./🗑️generated/interaction-vite-cache", import.meta.url)),
  test: {
    environment: "jsdom",
    maxWorkers: 1,
    include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🗺️element-host-registry/interaction-selection.test.ts"],
    includeSource: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🟦️.tsx"],
  },
});

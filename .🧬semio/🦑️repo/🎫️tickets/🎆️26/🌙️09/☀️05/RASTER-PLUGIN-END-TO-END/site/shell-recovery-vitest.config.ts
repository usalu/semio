import { fileURLToPath } from "node:url";
import { defineConfig } from "vitest/config";

export default defineConfig({
  root: fileURLToPath(new URL("../../../../../../../../", import.meta.url)),
  esbuild: { jsx: "automatic" },
  test: {
    include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛟️browser-recovery/🧪️tests/🟦️.test.tsx", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛟️browser-recovery/🧪️tests/replacement.test.ts"],
    environment: "jsdom",
    maxWorkers: 1,
  },
});

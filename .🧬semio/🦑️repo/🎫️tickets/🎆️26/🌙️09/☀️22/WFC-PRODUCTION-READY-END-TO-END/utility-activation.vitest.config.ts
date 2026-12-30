import { resolve } from "node:path";
import { defineConfig } from "vitest/config";

export default defineConfig({
  cacheDir: resolve(import.meta.dirname, "🗑️generated/utility-activation-vitest"),
  esbuild: { jsx: "automatic" },
  test: { environment: "jsdom", include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎯️requested-utility/🧪️tests/🙋️author-choice/🟦️.ts"], maxWorkers: 1 },
});

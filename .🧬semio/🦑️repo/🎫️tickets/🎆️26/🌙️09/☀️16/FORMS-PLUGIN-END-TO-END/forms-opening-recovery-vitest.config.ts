import { resolve } from "node:path";
import { defineConfig } from "vitest/config";

export default defineConfig({
  cacheDir: resolve(import.meta.dir, "🗑️generated/recovery-vitest"),
  test: {
    include: [
      "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛟️browser-recovery/🧪️tests/🟦️.test.tsx",
      "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚫️unloaded-document/🗄️keep-stored/🧪️tests/🐚️shell/🟦️.ts",
    ],
    environment: "jsdom",
    maxWorkers: 1,
    fileParallelism: false,
  },
});

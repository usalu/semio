import { resolve } from "node:path";
import { defineConfig } from "vitest/config";
export default defineConfig({
  cacheDir: resolve(import.meta.dirname,"🗑️generated","picked-vite"),
  test: { maxWorkers: 1, environment: "jsdom", include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📂️picked-file-opening/🧪️tests/cancel-resolution.test.tsx"] },
});

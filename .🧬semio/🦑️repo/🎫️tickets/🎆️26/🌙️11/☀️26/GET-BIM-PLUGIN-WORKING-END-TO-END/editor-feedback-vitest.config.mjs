import { resolve } from "node:path";
import { defineConfig } from "vitest/config";

export default defineConfig({
  cacheDir: resolve(import.meta.dirname, "🗑️generated", "editor-feedback-vite"),
  test: {
    environment: "jsdom",
    include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎞️editor-feedback/🟦️.tsx"],
    maxWorkers: 1,
  },
});

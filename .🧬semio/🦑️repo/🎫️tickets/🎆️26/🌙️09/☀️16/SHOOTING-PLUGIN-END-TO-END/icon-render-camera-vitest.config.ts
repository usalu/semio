import { resolve } from "node:path";
import { defineConfig } from "vitest/config";

export default defineConfig({
  root: resolve(import.meta.dirname, "../../../../../../..", "🧰️framework/🔨️modules/🖱️ui"),
  esbuild: { jsx: "automatic" },
  test: { include: ["🧪️tests/🖼️icon-render-camera/🟦️.tsx"], environment: "jsdom" },
});

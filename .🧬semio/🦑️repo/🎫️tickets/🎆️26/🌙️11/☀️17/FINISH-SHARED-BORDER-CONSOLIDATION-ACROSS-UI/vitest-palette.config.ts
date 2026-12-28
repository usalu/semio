import { defineConfig } from "vitest/config";
import { resolve } from "node:path";

const root = resolve(import.meta.dirname, "../../../../../../..");
export default defineConfig({
  root: resolve(root, "🧰️framework/🔨️modules"),
  resolve: { alias: { "bun:test": "vitest" } },
  plugins: [{ name: "test-source-directory", enforce: "pre", transform(code, id) {
    if (id.includes("🧩️suite/")) return code.replaceAll("import.meta.dir,", "import.meta.dirname,");
  } }],
  server: { fs: { strict: false } },
  test: {
    globals: true,
    environment: "node",
    setupFiles: [resolve(root, "🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧹️react-environment/🟦️.ts")],
    include: ["🖱️ui/🎨️styling/🧪️tests/🌈️computed-color-mix/🟦️.ts", "🖱️ui/🎨️styling/🧪️tests/🧩️suite/🎨️styling-resolve/🟦️.ts", "🔲️pixels/🎯️selection/🧪️tests/🟦️.ts"],
    testTimeout: 30000,
  },
});

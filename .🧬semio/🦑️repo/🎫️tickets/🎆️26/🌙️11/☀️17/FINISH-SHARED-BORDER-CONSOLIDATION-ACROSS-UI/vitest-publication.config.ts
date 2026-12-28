import { defineConfig } from "vitest/config";
import { resolve } from "node:path";

const root = resolve(import.meta.dirname, "../../../../../../..");
export default defineConfig({
  root: resolve(root, "🧰️framework/🛍️products/💻️os"),
  resolve: { alias: { "bun:test": "vitest" } },
  server: { fs: { strict: false } },
  test: {
    globals: true,
    environment: "node",
    include: ["🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🛑️mutation-barrier/🧪️tests/barrier.test.ts", "🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📤️turn-effects/🧪️tests/{operation*,publication-receipts}.test.ts", "🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🪟️spawned-program-session/📦️signed-archive/🟦️.ts"],
    testTimeout: 5000,
  },
});

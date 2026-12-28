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
    include: ["🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🎯️action-dispatch/🧪️tests/{🟦️,draft-query,mounted-download,original-media-dispatch}.test.ts"],
    testTimeout: 5000,
  },
});

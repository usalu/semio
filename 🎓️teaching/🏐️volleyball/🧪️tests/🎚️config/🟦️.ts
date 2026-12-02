// #region 🔌️Adapters
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
// #endregion 🔌️Adapters

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../📦️packages/🟦️typescript");

/** 🧪️ Vitest for `@teaching/volleyball`: every case under `🧪️tests/<case>/🟦️.ts`, found by a glob so a new case needs no edit here. */
export default {
  root,
  resolve: {
    alias: [{ find: /^@teaching\/volleyball$/u, replacement: resolve(root, "🟦️.ts") }],
  },
  test: {
    root,
    name: "@teaching/volleyball",
    mode: "test",
    testTimeout: 180_000,
    hookTimeout: 180_000,
    environment: "node",
    include: ["../../🧪️tests/*/🟦️.ts"],
    exclude: ["../../🧪️tests/🎚️config/🟦️.ts", "**/node_modules/**"],
    coverage: { include: ["🟦️.ts", "../../🧬️schema/**/🟦️.ts", "../../🔨️modules/**/🟦️.ts"] },
    passWithNoTests: false,
  },
};

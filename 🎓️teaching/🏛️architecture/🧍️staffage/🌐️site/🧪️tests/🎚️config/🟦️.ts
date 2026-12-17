// #region 🔌️Adapters
import { existsSync, readdirSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
// #endregion 🔌️Adapters

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../📦️packages/🟦️typescript");

const cases = resolve(root, "../../🧪️tests");
const adapters = readdirSync(cases).filter((name) => existsSync(resolve(cases, name, "🥒️.feature")));

/** 🧪️ Vitest runs the native suites. The feature adapters are invoked by repo test-file. */
export default {
  root,
  test: {
    root,
    name: "@teaching/staffage-site",
    mode: "test",
    environment: "node",
    include: ["../../🧪️tests/*/🟦️.ts"],
    exclude: ["../../🧪️tests/🎚️config/🟦️.ts", ...adapters.map((name) => `../../🧪️tests/${name}/🟦️.ts`), "**/node_modules/**"],
    passWithNoTests: false,
  },
};

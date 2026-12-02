// #region 🔌️Adapters
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
// #endregion 🔌️Adapters

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../../📦️packages/🟦️typescript");

/** 🌐️ Vitest in a DOM (jsdom) for the pets' pointer and keyboard suites: the hand's press, click and selection are DOM behaviour, so they run here rather than in the node config of `@semio-tech/pets`. */
export default {
  root,
  resolve: {
    alias: [{ find: /^@semio-tech\/pets$/u, replacement: resolve(root, "🟦️.ts") }],
  },
  test: {
    root,
    name: "@semio-tech/pets-dom",
    mode: "test",
    environment: "jsdom",
    include: ["../../🧪️tests/🤏️pet-handling/🟦️.tsx"],
    passWithNoTests: false,
  },
};

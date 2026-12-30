import { resolve } from "node:path";

const tests = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests";
export default {
  cacheDir: resolve(import.meta.dirname, "🗑️generated/spawned-owner"),
  esbuild: { jsx: "automatic" },
  test: {
    environment: "jsdom",
    include: ["🗃️shell-store-reducer/🟦️.ts", "🪟️spawned-program-session/🟦️.tsx"].map(path => resolve(tests, path)),
    maxWorkers: 1,
    fileParallelism: false,
  },
};

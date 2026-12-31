import { defineConfig } from "vitest/config";

const ui = "🧰️framework/🔨️modules/🖱️ui";
export default defineConfig({
  esbuild: { jsx: "automatic" },
  test: {
    include: [
      `${ui}/📱️device/🧪️tests/🔬️unit/🟦️.ts`,
      `${ui}/🧱️elements/📐️Layout/🧪️tests/🧩️component/🟦️.tsx`,
    ],
    environment: "jsdom",
    maxWorkers: 1,
    pool: "threads",
  },
});

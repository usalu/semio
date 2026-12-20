import { defineConfig } from "vitest/config";

const renderer = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine";

export default defineConfig({
  test: {
    environment: "jsdom",
    maxWorkers: 1,
    include: [
      ...[
        "🧪️tests/🔁️refresh-coalescing/🟦️.ts",
        "🧪️tests/🎟️resident-refresh-budget/🟦️.ts",
        "🧪️tests/🩺️window-fault/🟦️.ts",
        "🧪️tests/🎯️focus-window-of-kind/🟦️.ts",
        "🧱️elements/🏛️ShellHost/🧱️built-node-stores/window-bodies.test.tsx",
      ].map(file => `${renderer}/${file}`),
      "🧰️framework/🛍️products/💻️os/🧪️tests/🔍️plugin-module-resolution/🟦️.ts",
    ],
  },
});

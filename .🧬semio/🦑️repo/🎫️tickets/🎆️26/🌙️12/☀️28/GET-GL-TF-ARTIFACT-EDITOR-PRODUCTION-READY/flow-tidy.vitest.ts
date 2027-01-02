import { defineConfig } from "vitest/config";

export default defineConfig({
  test: {
    include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🪟️view-tools/🧪️tests/🟦️.test.ts"],
    environment: "jsdom",
    maxWorkers: 1,
  },
});

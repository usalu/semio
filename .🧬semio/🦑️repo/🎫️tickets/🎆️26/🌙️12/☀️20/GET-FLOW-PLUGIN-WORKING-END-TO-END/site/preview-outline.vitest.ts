import { defineConfig } from "vitest/config";

export default defineConfig({
  test: {
    environment: "jsdom",
    include: ["🧪️tests/🌳️outline/🟦️.tsx", "🔤️type-ahead/🟦️.test.tsx"],
  },
});

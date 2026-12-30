import { defineConfig } from "vitest/config";
export default defineConfig({
  test: {
    include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/{🧭️open-with,💾️natural-scope,🌱️spawn-native-json}/🟦️.{ts,tsx}"],
    environment: "jsdom",
    maxWorkers: 1,
  },
});

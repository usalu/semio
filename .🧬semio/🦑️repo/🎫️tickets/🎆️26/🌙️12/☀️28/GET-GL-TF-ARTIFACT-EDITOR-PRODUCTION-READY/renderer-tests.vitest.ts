import { defineConfig } from "vitest/config";

export default defineConfig({
  test: {
    include: [
      "🧪️tests/🛬️picked-files/🟦️.ts",
      "🧱️elements/🌐️World3dHost/🧪️tests/🧩️component/hover-publication-order.test.ts",
      "🧱️elements/🛠️ShellHelpers/🎞️media-import/🧪️tests/🟦️.test.ts",
    ],
    environment: "jsdom",
    maxWorkers: 1,
  },
});

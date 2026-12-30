import { defineConfig } from "vitest/config";

export default defineConfig({
  test: {
    include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🚦️input-order/keyboard-capture.test.tsx"],
    environment: "jsdom",
    maxWorkers: 1,
  },
});

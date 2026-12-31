import { defineConfig } from "vitest/config";

export default defineConfig({
  test: {
    include: [`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🪟️surface-look/🟦️.tsx`, `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/📥️inbound-request/🟦️.ts`],
    environment: "jsdom",
    maxWorkers: 1,
  },
});

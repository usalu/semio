import { defineConfig } from "vitest/config";

export default defineConfig({
  test: { include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🌤️view-environment/view-options.test.ts"], environment: "node", maxWorkers: 1 },
});

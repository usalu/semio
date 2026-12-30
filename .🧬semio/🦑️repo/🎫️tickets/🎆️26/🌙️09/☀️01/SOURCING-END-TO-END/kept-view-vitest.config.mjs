import { fileURLToPath } from "node:url";
import { defineConfig } from "vitest/config";

export default defineConfig({
  root: fileURLToPath(new URL("../../../../../../../", import.meta.url)),
  test: { environment: "jsdom", include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/💾️kept-view/🧪️tests/🟦️.tsx"] },
});

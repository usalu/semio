import { fileURLToPath } from "node:url";
import { defineConfig } from "vitest/config";

const component = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧪️tests/🧩️component";

export default defineConfig({
  root: fileURLToPath(new URL("../../../../../../../../", import.meta.url)),
  esbuild: { jsx: "automatic" },
  test: {
    include: [`${component}/🟦️.tsx`, `${component}/👯️twin-documents/🟦️.tsx`, `${component}/🛟️stored-file/🟦️.tsx`],
    environment: "jsdom",
    maxWorkers: 1,
  },
});

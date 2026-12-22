import { resolve } from "node:path";
import { defineConfig } from "vitest/config";

const root = resolve(import.meta.dirname, "../../../../../../..", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost");

export default defineConfig({
  root,
  resolve: { alias: [{ find: /^.*chromium-launch.*$/, replacement: resolve(import.meta.dirname, "raster-chromium-installed.ts") }] },
  test: {
    include: ["🧪️tests/📤️raster-export/🟦️.ts", "🧪️tests/📤️png-export/🟦️.ts"],
    environment: "node",
  },
});

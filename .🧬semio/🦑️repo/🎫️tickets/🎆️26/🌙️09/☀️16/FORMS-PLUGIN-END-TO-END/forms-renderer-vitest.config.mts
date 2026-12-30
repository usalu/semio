/** 🧪️ Runs the Forms renderer regressions without launching a browser or an unrelated build. */
import { join, resolve } from "node:path";
import { defineConfig } from "vitest/config";

const engine = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine";
const interpreter = `${engine}/🧱️elements/🗣️Interpreter`;

export default defineConfig({
  root: resolve(import.meta.dir, "../../../../../../.."),
  cacheDir: join(import.meta.dir, "🗑️generated/forms-renderer-vite"),
  test: {
    include: [
      `${engine}/🧪️tests/🧩️block-list-interaction/🟦️.tsx`,
      `${engine}/🧪️tests/🧩️block-list-presentation/🟦️.tsx`,
      `${interpreter}/✍️pending-inputs/🧪️tests/🧩️field.tsx`,
      `${interpreter}/✍️pending-inputs/🧪️tests/🧩️select.tsx`,
      `${interpreter}/✍️pending-inputs/🧪️tests/🟦️.ts`,
      join(import.meta.dir, "forms-zoned-date-time.test.ts"),
      `${interpreter}/🧪️tests/📉️file-shrink/🟦️.tsx`,
      "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/💾️kept-view/🪟️window-configs/🧪️tests/🟦️.ts",
      "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/💾️kept-view/🪟️window-configs/🧪️tests/shelf-reload.test.ts",
    ],
    environment: "jsdom",
    maxWorkers: 1,
  },
});

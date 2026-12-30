/** 🧰️ Runs the renderer release suites with browser DOM support. */
import { join } from "node:path";

const engine = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine";
const retirement = `${engine}/🧪️tests/🚪️program-retirement`;

export default {
  cacheDir: join(import.meta.dirname, "🗑️generated", "vite"),
  esbuild: { jsx: "automatic" },
  test: {
    environment: "jsdom",
    include: [
      `${retirement}/🟦️.ts`, `${retirement}/🔁️callbacks.tsx`, `${retirement}/🧰️replacement.ts`,
      `${engine}/🧪️tests/💾️natural-scope/🟦️.tsx`,
      `${engine}/🧪️tests/♿️retained-toggle-semantics/🟦️.tsx`,
      `${engine}/🧪️tests/♿️editable-controls/🟦️.tsx`,
      `${engine}/🧱️elements/🌐️World3dHost/🧪️tests/🚦️input-order/held-controls.test.tsx`,
    ],
    maxWorkers: 1,
  },
};

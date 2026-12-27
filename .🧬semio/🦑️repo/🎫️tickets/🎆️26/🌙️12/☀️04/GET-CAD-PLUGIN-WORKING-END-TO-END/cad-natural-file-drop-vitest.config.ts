/** 🛬️ Loads the existing natural file-drop tests without starting a browser or renderer build. */
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const renderer = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine";

export default {
  cacheDir: join(ticket, "🗑️generated", "natural-file-drop-cache"),
  test: {
    include: [
      renderer + "/🧪️tests/🛬️natural-file-drop/🟦️.ts",
      renderer + "/🧱️elements/🏛️ShellHost/🛬️natural-file-drop/🧪️tests/🟦️.ts",
    ],
    environment: "jsdom",
    css: true,
    maxWorkers: 1,
    fileParallelism: false,
    cache: false,
  },
};

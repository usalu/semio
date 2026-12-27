/** 🎮️ Runs the owned World3dHost device tests without loading the complete renderer graph. */
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const world = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost";

export default {
  cacheDir: join(ticket, "🗑️generated", "canvas-device-cache"),
  test: {
    include: [world + "/🧪️tests/🎮️canvas-device/🟦️.tsx"],
    environment: "jsdom",
    maxWorkers: 1,
    fileParallelism: false,
    cache: false,
    reporters: ["default"],
  },
};

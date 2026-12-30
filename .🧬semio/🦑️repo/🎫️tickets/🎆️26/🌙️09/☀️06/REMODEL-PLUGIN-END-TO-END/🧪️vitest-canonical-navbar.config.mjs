import { resolve } from "node:path";
import { fileURLToPath } from "node:url";

export default {
  cacheDir: fileURLToPath(new URL("./🗑️generated/vitest-canonical-navbar", import.meta.url)),
  test: {
    environment: "jsdom",
    include: [
      resolve("🧰️framework/🔨️modules/🖱️ui/🧪️tests/🔝️navbar-centered-band/🟦️.ts"),
      resolve("🧰️framework/🔨️modules/🖱️ui/🧱️elements/📐️Layout/🧪️tests/🧩️component/band-clearance.test.tsx"),
      resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎛️app-navbar/🟦️.tsx"),
    ],
    maxWorkers: 1,
    fileParallelism: false,
  },
};

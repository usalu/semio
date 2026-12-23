import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const repo = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../..");

export default {
  root: resolve(repo, "🧰️framework/🔨️modules/🖱️ui"),
  cacheDir: resolve(dirname(fileURLToPath(import.meta.url)), "🗑️generated/colour-wave2-curves-vitest"),
  test: { environment: "jsdom", include: ["🧱️elements/📍️PointPlot/🧪️tests/🧩️component/🟦️.tsx"] },
};

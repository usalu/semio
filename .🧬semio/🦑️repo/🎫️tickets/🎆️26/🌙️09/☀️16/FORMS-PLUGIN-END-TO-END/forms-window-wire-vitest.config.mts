/** 🪟️ Runs the authored app channel suites that own captured and restored window packs. */
import { resolve } from "node:path";
import { defineConfig } from "vitest/config";

const tests = "🧰️framework/🛍️products/💻️os/🧪️tests";
export default defineConfig({
  root: resolve(import.meta.dir, "../../../../../../.."),
  test: { include: [tests + "/🧾️app-channel-codec/🟦️.ts", tests + "/📞️app-channel-client/🟦️.ts"], maxWorkers: 1 },
});

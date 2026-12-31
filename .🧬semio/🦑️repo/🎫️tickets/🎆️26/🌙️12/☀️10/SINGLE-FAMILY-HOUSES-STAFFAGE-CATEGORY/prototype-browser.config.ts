import { fileURLToPath } from "node:url";
import { defineConfig } from "vitest/config";

export default defineConfig({
  root: fileURLToPath(new URL(".", import.meta.url)),
  cacheDir: fileURLToPath(new URL("./🗑️generated/prototype-vitest/", import.meta.url)),
  test: { include: ["prototype-browser.test.ts"], environment: "node", fileParallelism: false, maxWorkers: 1 },
});

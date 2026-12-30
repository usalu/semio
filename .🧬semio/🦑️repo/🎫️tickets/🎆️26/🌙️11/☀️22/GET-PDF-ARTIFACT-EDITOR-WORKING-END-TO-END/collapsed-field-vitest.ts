import { fileURLToPath } from "node:url";
import { defineConfig } from "vitest/config";

export default defineConfig({
  root: process.cwd(),
  cacheDir: fileURLToPath(new URL("./🗑️generated/collapsed-field-test-cache", import.meta.url)),
  test: { environment: "jsdom", globals: true, maxWorkers: 1, setupFiles: ["🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧹️react-environment/🟦️.ts"], include: ["🧰️framework/🔨️modules/🖱️ui/🧱️elements/✏️Input/🧪️tests/🧩️component/🟦️.tsx"] },
});

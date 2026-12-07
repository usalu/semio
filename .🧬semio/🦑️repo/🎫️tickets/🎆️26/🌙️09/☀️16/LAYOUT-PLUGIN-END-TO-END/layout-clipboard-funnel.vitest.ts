/** 📋 Runs the existing renderer command-funnel fixture through the repo-managed Vitest binary. */
import { dirname, resolve } from "node:path";
import { defineConfig } from "vitest/config";
export default defineConfig({
  root: resolve(dirname(import.meta.filename), "../../../../../../.."),
  test: { include: ["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧭️command-funnel/🟦️.ts"], maxWorkers: 1 },
});

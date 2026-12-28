import { resolve } from "node:path";
import { createRequire } from "node:module";

const { defineConfig } = createRequire(resolve("🏢️semio-tech/🎡️play/🔨️modules/🧪️e2e/🎚️config/🟦️.ts"))("@playwright/test");

export default defineConfig({
  testDir: import.meta.dirname,
  testMatch: "ifc-acceptance-worker.spec.ts",
  testIgnore: "**/🗑️generated/**",
  workers: 1,
});

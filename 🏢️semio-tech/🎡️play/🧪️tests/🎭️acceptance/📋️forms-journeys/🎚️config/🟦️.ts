/** 🎛️ Runs the Forms journeys against an already served origin (`PLAYWRIGHT_BASE_URL`), without preparing or starting a service. */
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { defineConfig } from "@playwright/test";
import e2e from "../../../../🔨️modules/🧪️e2e/🎚️config/🟦️.ts";

const journeys = resolve(dirname(fileURLToPath(import.meta.url)), "..");

export default defineConfig({
  ...e2e,
  testDir: journeys,
  testMatch: ["🟦️.ts"],
  testIgnore: ["**/🧰️driver/**", "**/🎚️config/**", "**/🧪️fixtures/**"],
  outputDir: process.env.FORMS_JOURNEY_OUTPUT ?? join(journeys, "../../../dist/reports/forms-journeys"),
  retries: 0,
  use: { ...e2e.use, actionTimeout: 30_000, screenshot: "only-on-failure" },
});

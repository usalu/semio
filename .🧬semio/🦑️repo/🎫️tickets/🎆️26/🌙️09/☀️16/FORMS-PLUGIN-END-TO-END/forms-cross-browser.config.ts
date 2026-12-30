/** 🌐️ Reuses the Forms smoke journeys for the additional desktop browser engines. */
import { mkdirSync, mkdtempSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";
import forms from "../../../../../../../🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/📋️forms-journeys/🎚️config/🟦️.ts";

const require = createRequire(import.meta.resolve("../../../../../../../🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/📋️forms-journeys/🟦️.ts"));
const { defineConfig, devices } = require("@playwright/test") as typeof import("@playwright/test");

const generated = join(import.meta.dirname, "🗑️generated");
const firefoxEnv = { ...process.env };
if (process.platform === "darwin") {
  mkdirSync(generated, { recursive: true });
  const profile = mkdtempSync(join(generated, "fx-"));
  firefoxEnv.MOZ_APP_DATA = join(profile, "app");
  firefoxEnv.MOZ_LOCAL_APP_DATA = join(profile, "cache");
  mkdirSync(firefoxEnv.MOZ_APP_DATA);
  mkdirSync(firefoxEnv.MOZ_LOCAL_APP_DATA);
}

export default defineConfig({
  ...forms,
  outputDir: process.env.FORMS_CROSS_BROWSER_OUTPUT ?? join(generated, "j-x/r"),
  workers: 1,
  projects: [
    { name: "firefox", use: { ...devices["Desktop Firefox"], launchOptions: { env: firefoxEnv } } },
    { name: "webkit", use: { ...devices["Desktop Safari"] } },
  ],
});

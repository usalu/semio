/** 🦊️ Tests a named Firefox profile with a synthetic local page. */
import assert from "node:assert/strict";
import { mkdtemp, rm } from "node:fs/promises";
import { join, resolve } from "node:path";
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🧰️tools/🎭️playwright/🟦️.ts";
const root = resolve(import.meta.dir, "../../../../../../..");
const { firefox } = await loadPlaywrightV1(root) as typeof import("playwright");
const profile = await mkdtemp(join(import.meta.dir, "🗑️generated", "firefox-profile-"));
try {
  const context = await firefox.launchPersistentContext(profile, { headless: true });
  try { const page = await context.newPage(); await page.goto("data:text/html,<title>profile-control</title><p>ready</p>"); assert.equal(await page.title(), "profile-control"); console.log("persistent profile control passed"); }
  finally { await context.close(); }
} finally { await rm(profile, { recursive: true, force: true }); }

/** 🦊 Checks Playwright Firefox startup with an explicit, disposable profile. */
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { firefox } from "playwright";

const root = process.argv[2];
if (!root) throw new Error("Provide a generated profile directory");
await mkdir(root, { recursive: true });
const profile = await mkdtemp(join(root, "profile-"));
try {
  const context = await firefox.launchPersistentContext(profile, { headless: true, timeout: 10_000, ...(process.argv[3] ? { executablePath: process.argv[3] } : {}) });
  try {
    const page = await context.newPage();
    await page.setContent("<title>Firefox profile probe</title>");
    if (await page.title() !== "Firefox profile probe") throw new Error("Unexpected page title");
    console.log("Firefox persistent profile launched and loaded a page");
  } finally { await context.close(); }
} finally { await rm(profile, { recursive: true, force: true }); }

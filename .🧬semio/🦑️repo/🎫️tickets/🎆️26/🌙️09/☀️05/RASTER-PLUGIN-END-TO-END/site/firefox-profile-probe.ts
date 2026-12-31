/** 🦊 Checks Playwright Firefox startup with an explicit, disposable profile. */
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { firefox } from "playwright";

const root = process.argv[2];
if (!root) throw new Error("Provide a generated profile directory");
await mkdir(root, { recursive: true });
const profile = await mkdtemp(join(root, "profile-"));
try {
  const executablePath = process.argv[3] === "--ephemeral" ? undefined : process.argv[3];
  const options = { headless: true, timeout: 10_000, executablePath };
  const browser = process.argv[3] === "--ephemeral" ? await firefox.launch(options) : undefined;
  try {
    const context = browser ? await browser.newContext() : await firefox.launchPersistentContext(profile, options);
    try {
      const page = await context.newPage();
      await page.setContent("<title>Firefox profile probe</title>");
      if (await page.title() !== "Firefox profile probe") throw new Error("Unexpected page title");
      console.log("Firefox loaded a page using a " + (browser ? "managed temporary" : "explicit persistent") + " profile");
    } finally { await context.close(); }
  } finally { await browser?.close(); }
} finally { await rm(profile, { recursive: true, force: true }); }

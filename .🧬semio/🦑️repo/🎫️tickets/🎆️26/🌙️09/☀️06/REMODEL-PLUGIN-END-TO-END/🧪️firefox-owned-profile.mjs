/** 🦊️ Tests managed Firefox with a disposable ticket-owned Playwright profile. */
import { createRequire } from "node:module";
import { mkdtemp, rm } from "node:fs/promises";
import { join, resolve } from "node:path";
const copy = process.env.SEMIO_PLAYGROUND_COPY ?? process.cwd();
const { firefox } = createRequire(resolve(copy, "package.json"))("@playwright/test");
const profile = await mkdtemp(join(import.meta.dir, "🗑️generated/fx-"));
let context;
try {
  context = await firefox.launchPersistentContext(profile, { headless: true, timeout: 20000 });
  const page = await context.newPage();
  await page.goto("data:text/html,<title>profile-probe</title>");
  if (await page.title() !== "profile-probe") throw Error("unexpected page title");
  console.log(JSON.stringify({ passed: true, version: context.browser()?.version(), profile: "ticket-owned disposable" }));
} finally { await context?.close(); await rm(profile, { recursive: true, force: true }); }

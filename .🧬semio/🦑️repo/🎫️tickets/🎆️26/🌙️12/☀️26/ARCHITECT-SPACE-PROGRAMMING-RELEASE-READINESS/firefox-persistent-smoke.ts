import { firefox } from "playwright";
import { mkdtemp, rm, stat } from "node:fs/promises";
import { resolve, join } from "node:path";
const profile = await mkdtemp(join(resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️26/ARCHITECT-SPACE-PROGRAMMING-RELEASE-READINESS/🗑️generated"), "firefox-profile-"));
let context;
try {
  console.log("created profile", (await stat(profile)).isDirectory());
  context = await firefox.launchPersistentContext(profile, { headless: true, timeout: 20_000 });
  console.log("Firefox persistent launch succeeded");
  const page = context.pages()[0] ?? await context.newPage();
  const response = await page.goto("http://127.0.0.1:6042/?example=demo", { waitUntil: "domcontentloaded", timeout: 20_000 });
  console.log("historical HTTP", response?.status());
  try { await page.locator("[data-shell-id][data-shell-ready]").first().waitFor({ timeout: 30_000 }); console.log("historical shell ready"); }
  catch { console.log("historical shell not ready within 30 seconds"); }
} catch (error) {
  console.error("persistent Firefox failed", error instanceof Error ? error.message : String(error));
  process.exitCode = 1;
} finally {
  await context?.close();
  await rm(profile, { recursive: true, force: true });
  console.log("profile removed");
}

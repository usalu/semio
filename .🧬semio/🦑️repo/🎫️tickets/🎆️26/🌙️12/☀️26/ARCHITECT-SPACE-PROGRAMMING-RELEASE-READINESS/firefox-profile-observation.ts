import { firefox } from "playwright";
import { mkdtemp, stat, readdir, rm } from "node:fs/promises";
import { resolve, join } from "node:path";
const profile = await mkdtemp(join(resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️26/ARCHITECT-SPACE-PROGRAMMING-RELEASE-READINESS/🗑️generated"), "firefox-observe-"));
let context;
try {
  const before = await stat(profile);
  console.log("profile preflight", JSON.stringify({ directory: before.isDirectory(), mode: (before.mode & 0o777).toString(8), bytes: Buffer.byteLength(profile) }));
  try { context = await firefox.launchPersistentContext(profile, { headless: true, timeout: 15_000 }); console.log("launch succeeded"); }
  catch (error) {
    const after = await stat(profile).catch(() => null);
    console.log("profile after failed launch", JSON.stringify({ exists: !!after, directory: after?.isDirectory() ?? false, entries: after ? (await readdir(profile)).slice(0, 12) : [] }));
    console.error("launch error", error instanceof Error ? error.message : String(error));
    process.exitCode = 1;
  }
  if (context) {
    const page = context.pages()[0] ?? await context.newPage();
    const response = await page.goto("http://127.0.0.1:6042/?example=demo", { waitUntil: "domcontentloaded", timeout: 20_000 });
    console.log("historical HTTP", response?.status());
    try { await page.locator("[data-shell-id][data-shell-ready]").first().waitFor({ timeout: 30_000 }); console.log("historical shell ready"); }
    catch { console.log("historical shell not ready within 30 seconds"); }
  }
} finally { await context?.close(); await rm(profile, { recursive: true, force: true }); console.log("profile removed"); }

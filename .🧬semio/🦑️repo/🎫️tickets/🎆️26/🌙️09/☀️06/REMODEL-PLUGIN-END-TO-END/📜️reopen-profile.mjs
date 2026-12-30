// ⏱️ Times the reopening of a saved reconstruction phase by phase. usage: node 📜️reopen-profile.mjs <base> <profile dir> <out dir> create|reload [times] [--trace]
import fs from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const repo = ticket.slice(0, ticket.indexOf("/.🧬semio/"));
process.env.PLAYWRIGHT_BROWSERS_PATH ??= `${repo}/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright`;
const { chromium } = createRequire(`${repo}/package.json`)("@playwright/test");
const [base, profile, outArg, mode, times = "1", ...flags] = process.argv.slice(2);
const out = resolve(outArg);
fs.mkdirSync(out, { recursive: true });
const sleep = ms => new Promise(done => setTimeout(done, ms));
const context = await chromium.launchPersistentContext(resolve(profile), { headless: true, channel: "chromium", viewport: { width: 1440, height: 900 }, locale: "en-US", args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
const page = context.pages()[0] ?? await context.newPage();
page.on("dialog", dialog => dialog.accept().catch(() => {}));
const logs = [];
page.on("console", message => { if (message.type() === "error" || /\[TRACE\]|semio/.test(message.text())) logs.push(message.text().slice(0, 300)); });
const text = async () => (await page.evaluate(() => document.body.innerText)).replace(/\n+/g, " | ");
const until = async (test, seconds, message) => { const end = Date.now() + seconds * 1000; for (;;) { const value = await test().catch(() => null); if (value) return value; if (Date.now() > end) throw Error(message); await sleep(500); } };

await page.addInitScript(() => {
  const seen = new Map();
  const mark = (name, detail) => { if (!seen.has(name)) { seen.set(name, performance.now()); performance.mark(`reopen.${name}`, { detail }); } };
  const look = () => {
    const cover = document.querySelector("[data-semio-browser-document-opening]");
    if (cover) {
      mark("cover");
      const bar = cover.querySelector("progress");
      if (bar?.hasAttribute("value")) { mark("transfer"); const share = bar.value / bar.max; if (share >= 0.5) mark("transferHalf"); if (share >= 0.99) mark("transferDone"); }
      else if (seen.has("transfer")) mark("load");
    } else if (seen.has("cover")) mark("uncovered");
    if (document.querySelector('[id="framework.window.remodelingMain"] canvas')) mark("canvas");
  };
  new MutationObserver(look).observe(document, { subtree: true, childList: true, attributes: true });
});

if (mode === "create") {
  await page.goto(base, { timeout: 120000 });
  await page.getByRole("button", { name: /Reconstruct sample photos/ }).first().click({ timeout: 90000 });
  await sleep(8000);
  const own = page.locator('[id$="remodeling-run.preset.fast"]').first();
  await until(() => own.isVisible(), 90, "no fast preset");
  await own.click();
  await until(async () => (await own.innerText()).includes("✓"), 20, "preset not marked");
  await page.locator('[id$="remodeling-run.create"]').first().click();
  await until(async () => /Your model is ready|The result is poor/.test(await text()), 900, "run never ended");
  await sleep(20000);
  console.log("created;", /Saved in this browser/.test(await text()) ? "saved" : "NOT saved");
} else {
  await page.goto(base, { timeout: 120000 });
  const cdp = flags.includes("--trace") ? await context.newCDPSession(page) : null;
  await until(async () => /Saved in this browser/.test(await text()) && !/Opening your saved/.test(await text()), 400, "not open");
  await sleep(5000);
  for (let i = 0; i < Number(times); i++) {
    const events = [];
    if (cdp) {
      cdp.removeAllListeners("Tracing.dataCollected");
      cdp.on("Tracing.dataCollected", data => events.push(...data.value));
      await cdp.send("Tracing.start", { transferMode: "ReportEvents", categories: "disabled-by-default-v8.cpu_profiler,v8,blink.user_timing,devtools.timeline" });
    }
    const from = Date.now();
    await page.reload({ timeout: 150000 });
    await until(async () => { const body = await text(); if (/could not be opened|Plugin Recovery/.test(body)) throw Error(body); return page.evaluate(() => performance.getEntriesByName("reopen.uncovered").length > 0); }, 300, "never uncovered");
    const uncovered = (Date.now() - from) / 1000;
    const marks = await page.evaluate(() => ({ marks: performance.getEntriesByType("mark").filter(e => e.name.startsWith("reopen.")).map(e => [e.name.slice(7), Math.round(e.startTime)]), measures: performance.getEntriesByName("semio.document.archive.transfer").map(e => ({ at: Math.round(e.startTime), ms: Math.round(e.duration), ...e.detail })) }));
    console.log(JSON.stringify({ uncovered, ...marks }));
    if (cdp) {
      const done = new Promise(finished => cdp.once("Tracing.tracingComplete", finished));
      await cdp.send("Tracing.end");
      await done;
      fs.writeFileSync(join(out, `trace-${i}.json`), JSON.stringify(events));
    }
    await sleep(4000);
  }
}
fs.writeFileSync(join(out, "console.log"), logs.join("\n"));
await context.close();

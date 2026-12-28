/** 🛑️ Exercises cancellation of a running annual calculation and recovery through the same controls. */
import {strict as assert} from "node:assert";
import {resolve} from "node:path";
import {serveStaticSite} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import {annualFromWindow, resultsExample} from "./files.ts";
import {ABORTED, ready, until, weather} from "./lib.ts";
import {families, listed} from "./model.ts";
import {args, chromium, siteContext} from "./site-context.ts";

const [site, output] = process.argv.slice(2);
assert.ok(site && output, "Expected the Pages and generated output directories");
const {server, url} = await serveStaticSite(resolve(site));
const browser = await chromium.launch({headless: true, args});
try {
  const page = await browser.newPage({locale: "en-GB", viewport: {width: 1600, height: 1000}});
  const failed = {count: 0};
  const context = siteContext(page, `${url}?plugin=energy`, resolve(output), "run-cancellation", failed);
  const region = page.locator('[id$="energy-simulation-live-region"]').first();
  const run = page.locator('[id$="energy-run"]').first();
  const start = page.locator('[id$="energy-run-start"]').first();
  const stop = page.locator('[id$="energy-run-abort"]').or(page.getByRole("button", {name: /^(Abort|Cancel run)$/u})).first();
  const zones = async () => (await listed(context, families().find(entry => entry.family === "zones")!)).map(row => [row.id, row.text]);
  const read = () => region.innerText({timeout: 750}).catch(() => "");
  await page.goto(context.url);
  assert.ok(await ready(context) && await resultsExample(context, "900"));
  const before = await zones();
  assert.ok(before.length);
  await page.getByRole("tab", {name: /^(Energy simulation|Simulation)$/u}).first().click();
  assert.ok(await weather(context));
  await start.click();
  const active = await until(async () => (/Running/u.test(await read()) && await stop.isEnabled({timeout: 500}).catch(() => false)) ? await run.innerText({timeout: 500}) : "", 25_000, 100);
  if (context.check("an active run advertises progress and cancellation", active, await read())) {
    await page.evaluate(() => {
      const observed = new Set<string>();
      const collect = () => {
        for (const node of document.querySelectorAll('[id$="energy-simulation-live-region"], [data-semio-transient-notice]')) observed.add(node.textContent ?? "");
      };
      const observer = new MutationObserver(collect);
      observer.observe(document.body, {subtree: true, childList: true, characterData: true});
      collect();
      Object.assign(window, {observedAbortStates: () => [...observed]});
    });
    await stop.click({timeout: 3000});
    const settled = await until(async () => /Aborted|No energy simulation run/u.test(await read()), 15_000, 125);
    const observed = await page.evaluate(() => (window as Window & {observedAbortStates: () => string[]}).observedAbortStates());
    context.check("the active run stops without finalizing", settled && !observed.some(state => /Finalized/u.test(state)), observed.join(" | "));
    context.check("the user sees that the run was cancelled", observed.some(state => ABORTED.test(state)), observed.join(" | "));
    context.check("abort preserves the exact model zones", JSON.stringify(await zones()) === JSON.stringify(before));
    context.check("the same document can finish a new annual run", await annualFromWindow(context));
  }
  context.check("no browser errors", !context.errors.length, JSON.stringify(context.errors));
  process.exitCode = failed.count ? 1 : 0;
} finally {
  await browser.close();
  await new Promise<void>(done => server.close(() => done()));
}

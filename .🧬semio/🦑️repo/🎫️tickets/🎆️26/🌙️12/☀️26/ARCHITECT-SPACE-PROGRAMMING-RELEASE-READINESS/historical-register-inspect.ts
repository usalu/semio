import { launchAcceptanceBrowserV1 } from "./playwright-engine.ts";
let browser, context;
try {
  browser = await launchAcceptanceBrowserV1();
  context = await browser.newContext({ locale: "en-GB", viewport: { width: 1440, height: 900 } });
  const page = await context.newPage(), errors: string[] = [], failures: string[] = [];
  page.on("pageerror", e => errors.push(e.message));
  page.on("requestfailed", r => failures.push(r.url() + " " + r.failure()?.errorText));
  await page.goto("http://127.0.0.1:6042/?example=demo", {waitUntil:"domcontentloaded",timeout:20_000});
  await page.locator("[data-shell-id][data-shell-ready]").first().waitFor({timeout:60_000});
  await page.locator('[data-surface-window-kind-id="architect-register"]').waitFor({timeout:20_000});
  console.log("register", (await page.locator('[data-surface-window-kind-id="architect-register"]').first().evaluate(e => e.outerHTML)).slice(0,10000));
  console.log("graph", (await page.locator('[data-surface-window-kind-id="architect-graph"]').first().evaluate(e => e.outerHTML)).slice(0,4000));
  console.log("text", (await page.locator("body").innerText()).slice(0,3500));
  console.log("errors", JSON.stringify(errors)); console.log("failed requests", JSON.stringify(failures));
} catch (error) { console.error("inspection failed",error instanceof Error?error.message:String(error)); process.exitCode=1; }
finally { await context?.close(); await browser?.close(); }

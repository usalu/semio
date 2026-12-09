import { chromium } from "./journey-kit.ts";

/** 🔬️ Diagnostic driver: loads the pane, then pauses the page with CDP and prints the stuck call stack and the pending requests. */
const browser = await chromium.launch({ channel: process.env.DIAG_CHANNEL as "chromium" | undefined, args: (process.env.DIAG_ARGS ?? "").split(" ").filter(Boolean) });
const context = await browser.newContext({ locale: "en-US", viewport: { width: 1600, height: 1000 } });
const page = await context.newPage();
const t0 = Date.now();
const stamp = () => `${((Date.now() - t0) / 1000).toFixed(0)}s`;
const open = new Map<string, string>();
page.on("request", request => open.set(request.url(), stamp()));
page.on("requestfinished", request => { open.delete(request.url()); console.log(stamp(), "done", request.url().slice(-100)); });
page.on("requestfailed", request => { console.log(stamp(), "requestfailed", request.url().slice(-120), request.failure()?.errorText); open.delete(request.url()); });
page.on("worker", worker => console.log(stamp(), "worker", worker.url().slice(-100)));
page.on("pageerror", error => console.log(stamp(), "pageerror", error.message.slice(0, 300)));
page.on("console", message => console.log(stamp(), "console", message.type(), message.text().slice(0, 400)));
await page.goto(process.env.PDF_PANE_URL!);
await Bun.sleep(30_000);
console.log(stamp(), "open requests", JSON.stringify([...open].map(([url, at]) => `${at} ${url.slice(-110)}`), null, 1));
const quick = <T>(promise: Promise<T>) => Promise.race([promise, Bun.sleep(5000).then(() => "TIMEOUT")]);
console.log(stamp(), "url", await quick(Promise.resolve(page.url())), "closed", page.isClosed());
console.log(stamp(), "eval 1", await quick(page.evaluate(() => 1)));
console.log(stamp(), "ready state", await quick(page.evaluate(() => document.readyState)));
const other = await browser.newPage();
console.log(stamp(), "other page eval", await quick(other.evaluate(() => 2)));
console.log(stamp(), "eval again", await quick(page.evaluate(() => document.documentElement.outerHTML.length)));
console.log(stamp(), "alive");
await browser.close();
process.exit(0);

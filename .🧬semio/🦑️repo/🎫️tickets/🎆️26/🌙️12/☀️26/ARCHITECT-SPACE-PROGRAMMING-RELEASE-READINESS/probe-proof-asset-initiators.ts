import { existsSync } from "node:fs";
import { chromium } from "playwright";

const origin = new URL(process.argv[2] ?? "http://127.0.0.1:6042");
if (origin.hostname !== "127.0.0.1") throw new Error("Expected a loopback proof server");
const browser = await chromium.launch({ channel: existsSync(chromium.executablePath()) ? undefined : "chrome" });
try {
  const context = await browser.newContext({ locale: "en-GB", viewport: { width: 1440, height: 900 } });
  const page = await context.newPage();
  const cdp = await context.newCDPSession(page);
  const started = performance.now();
  const noteworthy = (url: string) => /typst|font[^/]*\.(?:bin|wasm)|nodegraph/i.test(url);
  context.on("request", request => {
    if (noteworthy(request.url())) console.log("context", Math.round(performance.now() - started), new URL(request.url()).pathname, request.serviceWorker() ? "service-worker" : request.resourceType());
  });
  cdp.on("Network.requestWillBeSent", event => {
    if (!noteworthy(event.request.url)) return;
    console.log("initiator", Math.round(performance.now() - started), new URL(event.request.url).pathname, event.initiator.type,
      JSON.stringify(event.initiator.stack?.callFrames.slice(0, 5) ?? []));
  });
  await cdp.send("Network.enable");
  await page.goto(new URL("/?example=demo", origin).href);
  await page.getByRole("button", { name: "Reception", exact: true }).waitFor({ timeout: 30_000 });
  await page.waitForLoadState("networkidle");
  console.log("demo ready", Math.round(performance.now() - started));
} finally { await browser.close(); }

import { fileURLToPath } from "node:url";
import { firefox } from "playwright";
import { launchRasterFirefox } from "./raster-firefox-launch.ts";
import { runPreview } from "./serve.ts";
import { waitForDocumentOpening } from "./raster-opening-gate.ts";

const directory = process.argv[2];
if (!directory) throw new Error("Provide an installed raster site");
const cancellation = new AbortController();
const address = Promise.withResolvers<string>();
const server = runPreview(directory, 0, cancellation.signal, address.resolve);
server.catch(address.reject);
try {
  const origin = await address.promise;
  const browser = await launchRasterFirefox(options => firefox.launch(options));
  try {
    const context = await browser.newContext({ locale: "en-US", viewport: { width: 1600, height: 1050 } });
    await context.addInitScript({path: fileURLToPath(new URL("acceptance-harness.js", import.meta.url))});
    const page = await context.newPage();
    await page.goto(origin, {waitUntil: "commit", timeout: 45_000});
    await page.locator("[data-semio-os-ready][data-semio-artifact-id]").waitFor({state: "attached", timeout: 45_000});
    await page.keyboard.press("Escape");
    await waitForDocumentOpening(page, 25_000);
    const add = page.getByRole("button", {name: "Add pixel layer", exact: true}).filter({visible:true}).first();
    await add.evaluate(button => {
      const probe = { events: [] as object[] };
      (window as any).__rasterKeyProbe = probe;
      for (const type of ["keydown", "keypress", "keyup", "click"]) button.addEventListener(type, event => {
        queueMicrotask(() => probe.events.push({ type, trusted: event.isTrusted, defaultPrevented: event.defaultPrevented }));
      }, true);
      const preventDefault = Event.prototype.preventDefault;
      Event.prototype.preventDefault = function () {
        if (this.target === button && this.type !== "click") probe.events.push({ type: this.type, prevention: new Error().stack?.split("\n").slice(1, 5) });
        preventDefault.call(this);
      };
    });
    const layers = async () => await page.locator('[data-surface-id$=":raster-composite"]').getAttribute("data-layers-json");
    const untilAdded = () => page.waitForFunction(() => JSON.parse(document.querySelector('[data-surface-id$=":raster-composite"]')?.getAttribute("data-layers-json") ?? "[]").length > 0, undefined, {timeout: 10_000}).then(handle => handle.dispose());
    await add.press("Enter");
    await untilAdded().catch(() => undefined);
    const afterEnter = await layers();
    if (afterEnter === "[]") { await add.click(); await untilAdded().catch(() => undefined); }
    console.log(JSON.stringify({ afterEnter, afterPointer: await layers(), events: await page.evaluate(() => (window as any).__rasterKeyProbe.events) }));
  } finally { await browser.close(); }
} finally { cancellation.abort(); await server; }

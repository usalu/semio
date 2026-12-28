import { realpath } from "node:fs/promises";
import { resolve, sep } from "node:path";
import { ensureRepositoryBrowserPathV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🧰️preparation/🟦️.ts";

const root = await realpath(process.argv[2]!);
ensureRepositoryBrowserPathV1(process.cwd(), process.env);
const { chromium } = await import("playwright");
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  async fetch(request) {
    const path = resolve(root, "." + decodeURIComponent(new URL(request.url).pathname === "/" ? "/index.html" : new URL(request.url).pathname));
    const file = await realpath(path).catch(() => undefined);
    return file?.startsWith(root + sep) ? new Response(Bun.file(file)) : new Response(null, { status: 404 });
  },
});
try {
  const browser = await chromium.launch({ args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
  try {
    const context = await browser.newContext({ locale: "en-US", viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });
    const page = await context.newPage();
    page.on("pageerror", error => console.error("page error", error.message));
    page.on("response", response => { if (!response.ok()) console.error("HTTP", response.status(), response.url()); });
    await page.goto(server.url.href, { waitUntil: "domcontentloaded" });
    await page.locator("html[data-semio-os-ready],html[data-semio-os-error]").waitFor({ timeout: 60_000 });
    await page.getByRole("tabpanel", { name: "Workpiece", exact: true }).waitFor({ timeout: 60_000 });
    await page.getByText(/Opening example Demo/u).first().waitFor({ state: "hidden", timeout: 60_000 });
    await page.getByRole('button',{name:'Panel',exact:true}).tap();
    const catalogue=page.getByRole('button',{name:'Catalogue',exact:true}).filter({visible:true}).first();await catalogue.tap();
    const row=page.getByRole('treeitem',{name:'Generic Saw — Cut',exact:true});await row.waitFor({timeout:15000}); console.log('ROW',await row.evaluate(e=>e.outerHTML));
    const place=row.getByRole('button',{name:'Place capability'}); console.log('PLACE',JSON.stringify({visible:await place.isVisible(),box:await place.boundingBox()}));await place.tap({timeout:10000});await page.waitForTimeout(3000);console.log('ARMED',await page.locator('body').innerText());
    const panel=page.getByRole('button',{name:'Panel',exact:true});if(await panel.isVisible())await panel.tap();await page.waitForTimeout(1000);console.log('PANEL-CLOSED',JSON.stringify({body:await page.locator('body').innerText(),host:await page.locator('[data-window-instance-id="process-workpiece"]').getAttribute('data-selection-json')}));
    console.log('PRE-UTILITIES',await page.locator('#root').ariaSnapshot());await page.getByRole('button',{name:'Utilities',exact:true}).tap();await page.waitForTimeout(1000);console.log('UTILITIES',await page.locator('#root').ariaSnapshot());await page.getByRole('button',{name:'Select',exact:true}).tap();await page.waitForTimeout(3000);console.log('AFTER-SELECT',JSON.stringify({body:await page.locator('body').innerText(),selection:await page.locator('[data-window-instance-id="process-workpiece"]').getAttribute('data-selection-json')}));
  } finally { await browser.close(); }
} finally { await server.stop(true); }

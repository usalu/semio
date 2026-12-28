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
    const canvas=page.getByRole('tabpanel',{name:'Workpiece',exact:true}).locator('canvas').first();const box=await canvas.boundingBox();console.log('BOX',JSON.stringify(box));if(!box)throw Error('missing canvas');const x=Math.max(50,Math.min(340,box.x+box.width*.5)),y=Math.max(150,Math.min(650,box.y+box.height*.5));const cdp=await context.newCDPSession(page);const touch=async(type:string,points:any[])=>cdp.send('Input.dispatchTouchEvent',{type,touchPoints:points});
    await touch('touchStart',[{x,y,id:1}]);await page.waitForTimeout(1000);console.log('TOUCH-START',JSON.stringify({body:await page.locator('body').innerText(),ghost:await page.locator('[data-window-instance-id="process-workpiece"]').getAttribute('data-engagement-preview-json'),canvas:await canvas.evaluate(e=>e.outerHTML)}));await touch('touchMove',[{x:x+35,y:y+15,id:1}]);await page.waitForTimeout(2500);console.log('HELD',JSON.stringify({canvas:await canvas.evaluate(e=>e.outerHTML),ghost:await page.locator('[data-window-instance-id="process-workpiece"]').getAttribute('data-engagement-preview-json'),body:await page.locator('body').innerText()}));await touch('touchEnd',[]);await page.waitForTimeout(4000);console.log('RELEASED',JSON.stringify({canvas:await canvas.evaluate(e=>e.outerHTML),ghost:await page.locator('[data-window-instance-id="process-workpiece"]').getAttribute('data-engagement-preview-json'),body:await page.locator('body').innerText(),buttons:await page.getByRole('button').evaluateAll(es=>es.map(e=>({label:e.getAttribute('aria-label'),title:e.getAttribute('title'),text:e.textContent})).filter(x=>x.label||x.title||x.text))}));
  } finally { await browser.close(); }
} finally { await server.stop(true); }

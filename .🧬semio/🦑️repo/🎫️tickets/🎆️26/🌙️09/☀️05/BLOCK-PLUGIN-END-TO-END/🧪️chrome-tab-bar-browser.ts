import assert from "node:assert/strict";
import { chromium } from "playwright";

const build = await Bun.build({
 entrypoints: ["./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END/🧪️chrome-tab-bar-fixture.tsx"],
 target: "browser", format: "esm", define: { "process.env.NODE_ENV": JSON.stringify("production") },

});
assert.ok(build.success, build.logs.join("\n"));
const module = await build.outputs[0]!.text();
const browser = await chromium.launch({ channel: "chrome" });
try {
 const page = await browser.newPage();
 await page.route("http://127.0.0.1:19747/**", route => new URL(route.request().url()).pathname === "/panel.js"
  ? route.fulfill({ contentType: "text/javascript", body: module })
  : route.fulfill({ contentType: "text/html", body: `<!doctype html><style>
    [data-slot="panel-chrome-tab-bar"]:not([data-panel-chrome-tab-bar-placeholder]) {
      box-sizing:border-box; width:var(--test-tab-width,128px); border:2px solid; padding:4px;
    }
    body {margin:0;}
    main {position:relative;}
    [data-slot="panel"] {position:absolute;box-sizing:border-box;}
    [data-slot="panel"] > :first-child {width:2000px;}
    [data-slot="navbar-trailing-chrome"] {box-sizing:border-box; width:112px; border:2px solid; }
    @media (max-width:640px) { [data-slot="navbar-trailing-chrome"] {width:64px;} }
    </style><main></main><script type="module" src="/panel.js"></script>` }));
 await page.goto("http://127.0.0.1:19747/");
 const folded = page.locator('[data-slot="panel-chrome-tab-bar"]:not([data-panel-chrome-tab-bar-placeholder])');
 const parked = page.locator('[data-panel-chrome-tab-bar-placeholder]');
 const render = (visible: boolean) => page.evaluate(value => (window as Window & { renderSemioChrome: (open: boolean) => void }).renderSemioChrome(value), visible);
 const read = () => folded.evaluate(element => new Promise<number>(resolve => {
  const observer = new ResizeObserver(() => {
   observer.disconnect();
   requestAnimationFrame(() => resolve(element.getBoundingClientRect().width));
  });
  observer.observe(element, { box: "border-box" });
 }));
 await folded.waitFor();
 const foldedTab = folded.locator('[data-slot="panel-tab-button"][id="inspector"]');
 assert.equal(await foldedTab.getAttribute("aria-pressed"), "false");
 assert.equal(await foldedTab.getAttribute("data-active"), null);
 assert.equal(await read(), 128);
 await page.evaluate(() => document.documentElement.style.setProperty("--test-tab-width", "144px"));
 const measured = await read();
 assert.equal(measured, 144);
 await foldedTab.press("Enter");
 await parked.waitFor({ state: "attached" });
 assert.equal(await parked.evaluate(element => (element as HTMLElement).style.width), measured + "px");
 assert.equal(await parked.getAttribute("aria-hidden"), "true");
 assert.equal(await parked.locator('[data-slot="panel-tabs"]').count(), 0);
 await page.evaluate(() => window.dispatchEvent(new Event("resize")));
 await page.waitForFunction(() => (document.querySelector('[data-panel-chrome-tab-bar-placeholder]') as HTMLElement).style.width === "");
 await page.evaluate(() => document.documentElement.style.setProperty("--test-tab-width", "112px"));
 await render(false);
 assert.equal(await read(), 112);
 await render(true);
 await parked.waitFor({ state: "attached" });
 assert.equal(await parked.evaluate(element => (element as HTMLElement).style.width), "112px");
 const navbarResult = () => page.evaluate(() => {
  const shell = document.querySelector<HTMLElement>('[data-slot="navbar-trailing-chrome"]')!;
  return {
   width: shell.getBoundingClientRect().width, reserved: shell.style.minWidth,
   published: (window as Window & { readSemioTrailingWidth: () => number }).readSemioTrailingWidth(),
  };
 });
 const panel = page.locator('[data-slot="panel"][data-anchor="top-right"]');
 const measurePanel = () => panel.evaluate(element => {
  const box = element.getBoundingClientRect();
  return { width: Math.round(box.width), end: Math.round(window.innerWidth - box.right) };
 });
 const navbar = page.locator('[data-slot="navbar-trailing-chrome"]');
 await navbar.waitFor();
 await page.waitForFunction(() => document.querySelector<HTMLElement>('[data-slot="navbar-trailing-chrome"]')?.style.minWidth === "112px");
 assert.deepEqual(await navbarResult(), { width: 112, reserved: "112px", published: 112 });
 assert.deepEqual(await measurePanel(), { width: 1152, end: 112 });
 await page.setViewportSize({ width: 620, height: 720 });
 await page.waitForFunction(() => document.querySelector<HTMLElement>('[data-slot="navbar-trailing-chrome"]')?.style.minWidth === "64px");
 assert.deepEqual(await navbarResult(), { width: 64, reserved: "64px", published: 64 });
 assert.deepEqual(await measurePanel(), { width: 556, end: 64 });
 await page.setViewportSize({ width: 630, height: 720 });
 await page.waitForFunction(() => document.querySelector<HTMLElement>('[data-slot="navbar-trailing-chrome"]')?.style.minWidth === "64px");
 assert.deepEqual(await navbarResult(), { width: 64, reserved: "64px", published: 64 });
 console.log("Chromium verified folded tab semantics, keyboard opening, both parked widths and responsive navbar clearance and both open-panel width limits");
} finally { await browser.close(); }

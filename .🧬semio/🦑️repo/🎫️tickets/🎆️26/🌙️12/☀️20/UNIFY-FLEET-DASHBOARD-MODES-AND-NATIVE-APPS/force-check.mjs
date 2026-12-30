import { strict as assert } from "node:assert";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";

const { chromium } = createRequire(import.meta.url)("playwright");
const root = resolve(process.argv[2]);
const read = file => readFileSync(join(root, file), "utf8");
const html = read("index.html").replace(/^\/\* ([\w-]+\.(?:js|css)) \*\/$/gm, (_, file) => read(file));
const style = file => read("../../../../../🔨️modules/🖱️ui/🎨️styling/" + file + "/🎨️.css")
  .replace(/^@(?:import|plugin|source) .*$/gm, "").replace(/^@theme(?: inline)? {/gm, ":root {");
const now = Date.now();
const fixture = {
  localId: "g1-server", mesh: [{target:"g1-m01",ok:true,at:now},{target:"g1-m02",ok:false,at:now}],
  outlets: [
    {id:"strip-0",device:"strip",channel:0,origin:"g1-m01",label:"Bench",binding:"declared",fresh:true,on:true,watts:18,atMs:now},
    {id:"strip-1",device:"strip",channel:1,origin:"g1-m02",label:"Rack",binding:"inferred",fresh:true,on:true,watts:23,atMs:now}
  ],
  nodes: [
    {id:"g1-server",os:"linux",at:now,cpu:7,memory:24},
    {id:"g1-m01",os:"macos",hardware:"M3",at:now,cpu:16,memory:33},
    {id:"g1-m02",os:"windows",at:now,cpu:15,memory:28}
  ]
};
const browser = await chromium.launch({executablePath:process.env.CHROME_BIN || undefined,headless:true});
try {
  const page = await browser.newPage({viewport:{width:1360,height:860},locale:"en-US",reducedMotion:"reduce"});
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  await page.route("https://force.test/**", route => {
    const path = new URL(route.request().url()).pathname;
    if(path === "/")return route.fulfill({contentType:"text/html",body:html});
    if(path === "/style/palette.css")return route.fulfill({contentType:"text/css",body:style("🎨️palette")});
    if(path === "/style/ui.css")return route.fulfill({contentType:"text/css",body:style("🖌️ui")});
    if(path.startsWith("/api/"))return route.fulfill({json:fixture});
    return route.fulfill({status:404});
  });
  await page.goto("https://force.test/");
  await page.evaluate(fixture => { token = "fixture"; state = fixture; view = "topology"; render(); }, fixture);
  await page.locator('[data-mode="force"]').click();
  assert.equal(await page.locator(".force-node").count(), 6);
  assert.equal(await page.locator(".force-world .force-edge").count(), 6);
  const target = page.locator('[data-force-id="machine:g1-m01"]');
  await target.hover();
  await page.locator(".force-reading").getByText("M3",{exact:true}).waitFor();
  await target.focus();
  await page.keyboard.press("Enter");
  assert.equal(await target.getAttribute("aria-pressed"), "true");
  const original = await target.getAttribute("transform");
  await page.keyboard.press("ArrowRight");
  const moved = await target.getAttribute("transform");
  assert.notEqual(moved, original);
  await page.evaluate(() => render());
  assert.equal(await target.getAttribute("transform"), moved);
  assert.equal(await page.evaluate(() => document.activeElement?.dataset.forceId), "machine:g1-m01");
  const box = await target.boundingBox();
  assert(box);
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await page.mouse.down();
  await page.mouse.move(box.x + box.width / 2 + 24, box.y + box.height / 2 + 16, {steps:4});
  await page.mouse.up();
  assert.notEqual(await target.getAttribute("transform"), moved);
  const world = page.locator(".force-world");
  const camera = await world.getAttribute("transform");
  await page.getByRole("button",{name:"Zoom in",exact:true}).click();
  assert.notEqual(await world.getAttribute("transform"), camera);
  await page.getByRole("button",{name:"Reset layout",exact:true}).click();
  await target.focus();
  await page.locator("#language").selectOption("de");
  await page.getByRole("button",{name:"Anordnung zurücksetzen"}).waitFor();
  await page.setViewportSize({width:390,height:750});
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true);
  assert.deepEqual(errors, []);
  console.log("Force graph rendered the machine, power and mesh fixture and passed pointer, keyboard, locale and mobile checks.");
} finally {
  await browser.close();
}

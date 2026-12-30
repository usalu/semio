/** 🛟 Checks recovery and IFC downloads under the two supported Pages URL layouts. */
import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { chromium } from "playwright";
import { inspectStandaloneIfcPages } from "./ifc-standalone-inventory.ts";

const directory = process.env.IFC_POC_TEST_DIR;
if (!directory) throw new Error("Set IFC_POC_TEST_DIR to the isolated IFC build");


test("Pages recovery opens the editor and exports the example at either mount", async () => {
  const {files:inventory}=await inspectStandaloneIfcPages(directory);
  const visible=inventory.filter(asset=>!asset.path.startsWith(".")&&asset.path!=="CNAME");
  const type=(name:string)=>name.endsWith(".html")?"text/html; charset=utf-8":name.endsWith(".js")?"text/javascript; charset=utf-8":"application/octet-stream";
  const bodies=new Map(await Promise.all(visible.map(async ({path})=>[path,await readFile(resolve(directory,path))] as const)));
  const chunks=visible.map(asset=>asset.path).filter(name=>name.startsWith("ifc-chunk-"));
  const browser = await chromium.launch();
  try {
    for (const [origin, base, label] of [
      ["https://ifc-fixture.github.io", "/ifc.semio-tech.com/", "Open IFC editor"],
      ["https://ifc.semio-tech.com", "/", "IFC-Editor öffnen"],
    ]) {
      const context = await browser.newContext({ acceptDownloads: true, serviceWorkers: "block" });
      try {
        const requests=new Set<string>();
        await context.route("**/*", async route => {
          const url = new URL(route.request().url());
          if (url.origin !== origin || !url.pathname.startsWith(base)) return route.abort();
          const name = url.pathname.slice(base.length) || "index.html";
          const known=bodies.has(name),file=known?name:"404.html";
          if(known)requests.add(name);
          await route.fulfill({status:known?200:404,contentType:type(file),body:bodies.get(file)});
        });
        const page = await context.newPage();
        page.setDefaultTimeout(10000);
        const missing = await page.goto(origin + base + "projects/levels/missing?ignored=1");
        expect(missing?.status()).toBe(404);
        await page.getByRole("link", { name: label, exact: true }).click();
        expect(page.url()).toBe(origin + base);
        await page.locator("#language").selectOption("en");
        await page.locator("#sample").click();
        await page.getByText("Ready · 0 diagnostics", { exact: true }).waitFor();
        expect(chunks.every(name=>requests.has(name))).toBe(true);
        const [download] = await Promise.all([page.waitForEvent("download"), page.locator("#export").click()]);
        expect((await readFile(await download.path())).equals(bodies.get("wall.ifc")!)).toBe(true);
      } finally {
        await context.close();
      }
    }
  } finally {
    await browser.close();
  }
}, 60000);

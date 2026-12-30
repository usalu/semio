import { chromium } from "playwright";
import assert from "node:assert/strict";
const browser = await chromium.launch({headless:true});
try {
  const page = await browser.newPage();
  const errors = [];
  page.on("pageerror", e => errors.push(e.message));
  await page.goto(new URL("../🗑️generated/grid2d-poc.html",import.meta.url).href);
  await page.selectOption("#language","en");
  await page.locator(".cell").first().click();
  assert.equal(await page.locator(".pinned").count(),1);
  assert.equal(await page.evaluate(() => document.activeElement === document.querySelector(".cell")),true);
  await page.evaluate(() => {document.querySelector("#solve").click();document.querySelector("#cancel").click();});
  assert.match(await page.locator("#status").textContent(),/^Cancelled · 0 operations · 0 backtracks$/);
  assert.equal(await page.evaluate(() => document.activeElement === document.querySelector(".cell")),true);
  await page.evaluate(() => document.querySelector("#solve").click());
  await page.waitForFunction(() => document.querySelector("#status").textContent.includes("operations") && !document.querySelector("#status").textContent.includes("0 operations"));
  assert.equal(await page.evaluate(() => document.activeElement === document.querySelector(".cell")),true);
  await page.waitForFunction(() => document.querySelector("#status").textContent.startsWith("Solved"),null,{timeout:30000});
  assert.equal(await page.locator(".cell svg").count(),144);
  assert.equal(await page.locator(".pinned").count(),1);
  assert.equal(await page.evaluate(() => domains.every((mask,i) => {
    const tile = model.tiles[Math.log2(mask)];
    return tile && (i%12===11 || tile.edges[1]===model.tiles[Math.log2(domains[i+1])].edges[3]) &&
      (i>=132 || tile.edges[2]===model.tiles[Math.log2(domains[i+12])].edges[0]);
  })),true);
  assert.deepEqual(errors,[]);
  await page.locator("#switchLanguage").click();
  assert.match(await page.locator("#status").textContent(),/Gelöst/);
  await page.locator("#clear").click();
  await page.selectOption("#tile","1");
  await page.locator(".cell").nth(0).click();
  await page.selectOption("#tile","2");
  await page.locator(".cell").nth(1).click();
  await page.locator("#solve").click();
  await page.waitForFunction(() => document.querySelector("#status").textContent.startsWith("Keine Lösung"),null,{timeout:30000});
  await page.locator("#clear").click();
  await page.selectOption("#size","24");
  await page.locator("#solve").click();
  await page.locator("#cancel").click();
  assert.match(await page.locator("#status").textContent(),/Abgebrochen/);
  console.log("Browser language, pin, valid solved grid, contradiction, cancellation and German switch passed.");
} finally { await browser.close(); }

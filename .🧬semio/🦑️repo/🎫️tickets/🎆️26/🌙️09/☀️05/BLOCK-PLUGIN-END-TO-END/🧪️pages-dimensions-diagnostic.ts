import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium } from "playwright";
import forest from "./🔣️forest-mesh-delivery.json" with { type: "json" };
const origin = new URL(process.argv[2] ?? "");
assert.equal(origin.hostname, "127.0.0.1");
const out = process.env.SEMIO_BROWSER_DIAGNOSTICS!;
await mkdir(out, { recursive: true });
const browser = await chromium.launch({channel: process.argv[3] ?? "chrome"});
const reports = [];
try {
 for (const variant of ["block3d", "block5d"]) {
  const context = await browser.newContext({locale:"en-US", viewport:{width:1440,height:900}});
  const page = await context.newPage();
  const errors: string[] = [];
  page.on("pageerror", error => errors.push(error.message));
  page.on("console", message => { if (message.type() === "error") errors.push(message.text()); });
  const started = Date.now();
  try {
   const response = await page.goto(new URL(`/${variant}/`, origin).href, {waitUntil:"domcontentloaded", timeout:45000});
   assert.ok(response?.ok(), `page returned ${response?.status()}`);
   try { await page.waitForFunction((ids) => { const cover = document.querySelector("[data-semio-document-switch]"); return !!document.querySelector("[data-semio-os-ready]") && (!cover || !(cover as HTMLElement).getClientRects().length) && ids.every(id => document.querySelector(`[data-surface-id="${id}"] canvas`)); }, variant === "block3d" ? ["window:block3d-world"] : ["window:block5d-board", "window:block5d-world"], {timeout:45000}); } catch {}
   await page.waitForTimeout(3000);
   const state = await page.evaluate((mesh) => {
    const visible = (el: Element | null) => !!el && !!(el as HTMLElement).getClientRects().length && getComputedStyle(el).visibility !== "hidden";
    const covers = [...document.querySelectorAll("[data-semio-document-switch]")].map(e => ({visible:visible(e), text:e.textContent?.trim().slice(0,200)}));
    const surfaces = [...document.querySelectorAll("[data-surface-id]")].map(e => ({id:e.getAttribute("data-surface-id"), visible:visible(e),canvas:!!e.querySelector("canvas"),mesh:(e.getAttribute("data-meshes-json") ?? "").includes(mesh),meshData:(e.getAttribute("data-meshes-json") ?? "").slice(0,1500)}));
    return {ready:!!document.querySelector("[data-semio-os-ready]"),error:document.documentElement.getAttribute("data-semio-os-error-detail"),covers,surfaces};
   }, forest.identity);
   const report = {variant,elapsedMs:Date.now()-started,url:page.url(),...state,errors}; reports.push(report);
   await page.screenshot({path:join(out,`${variant}-desktop.png`)});
   console.log(JSON.stringify(report));
  } catch (error) { const report={variant,elapsedMs:Date.now()-started,error:String(error),errors}; reports.push(report); console.log(JSON.stringify(report)); }
  finally {await context.close();}
 }
 await writeFile(join(out,"dimensions.json"),JSON.stringify(reports,null,2)+"\n");
} finally {await browser.close();}

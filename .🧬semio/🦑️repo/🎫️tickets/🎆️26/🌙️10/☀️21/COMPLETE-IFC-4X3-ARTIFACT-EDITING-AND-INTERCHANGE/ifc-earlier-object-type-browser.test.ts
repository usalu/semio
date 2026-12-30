import {awaitIfcBrowserOpen} from "./ifc-browser-open.ts";
import { test } from "bun:test";
import { expect } from "@playwright/test";
import { chromium } from "playwright";
import { readFile,writeFile } from "node:fs/promises";
import { basename,join,resolve } from "node:path";
import { pathToFileURL } from "node:url";
import vectors from "./ifc-earlier-object-type-cases.json";
const directory=resolve(process.env.IFC_POC_TEST_DIR??join(import.meta.dirname,"🗑️generated/ifc-object-type-v1"));
const capture=resolve(process.env.IFC_CAPTURE_DIR??join(import.meta.dirname,"🗑️generated"));
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
test("earlier-edition Object type edit, selection and history",async()=>{
 const {server,origin}=await serveStaticSite(directory),browser=await chromium.launch();
 try{
  const page=await browser.newPage({acceptDownloads:true});await page.goto(origin);
  const download=async()=>{await expect(page.locator("#export")).toBeEnabled();const [saved]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);const result=await readFile((await saved.path())!);await expect(page.locator("#export")).toBeEnabled();return result;};
  for(const [index,row] of vectors.fixtures.filter(row=>row.entityId==="30"||row.entityId==="17").entries()){
   await page.locator("#language").selectOption(row.edition==="IFC4"?"en":"de");
   await page.locator("#editor").waitFor({state:"visible"});
   await page.locator("#file").setInputFiles(row.fixture);await awaitIfcBrowserOpen(page,basename(row.fixture),index>0);await page.waitForFunction(e=>document.querySelector("h1")?.textContent===e,row.edition);
   await page.locator("#entity").selectOption(row.entityId);await page.locator("#field").selectOption("objectType");
   await expect(page.locator("#apply")).toBeEnabled();await expect(page.locator("#unset")).toBeDisabled();
   await page.locator("#name").fill(row.expectedObjectType);await page.locator("#apply").click();await expect(page.locator("#undo")).toBeEnabled();
   const source=await readFile(row.fixture,"utf8"),expected=Buffer.from(source.replace(row.beforeLine,row.afterLine)),actual=await download();expect(actual).toEqual(expected);
   await writeFile(join(capture,`ifc-object-type-${row.edition}.ifc`),actual);
   await page.locator("#undo").click();await expect(page.locator("#redo")).toBeEnabled();expect(await page.locator("#entity").inputValue()).toBe(row.entityId);expect(await download()).toEqual(Buffer.from(source));
   await page.locator("#redo").click();await expect(page.locator("#name")).toHaveValue(row.expectedObjectType);await expect(page.locator("#redo")).toBeDisabled();expect(await download()).toEqual(actual);
   if(row.edition==="IFC4"){
    await page.locator("#name").fill("x".repeat(256));await page.locator("#apply").click();await expect(page.locator("#status")).toContainText("Object type is invalid or too long");expect(await download()).toEqual(actual);
   }
  }
 }finally{await browser.close();await closeStaticSite(server);}
},120000);

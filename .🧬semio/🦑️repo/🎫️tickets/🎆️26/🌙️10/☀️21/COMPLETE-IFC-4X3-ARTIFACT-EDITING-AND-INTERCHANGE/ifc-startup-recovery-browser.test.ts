/** 🌐 Keeps the standalone chooser recoverable through a brief network or module outage. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import Ajv from "ajv";
import vector from "./ifc-startup-recovery-cases.json";
import schema from "./ifc-startup-recovery-cases.schema.json";

const directory=resolve(process.env.IFC_POC_TEST_DIR??resolve(import.meta.dirname,"🗑️generated/r311-ordinary"));
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);

test("the selected locale opens automatically after a short startup outage",async()=>{
  expect(new Ajv({strict:true}).validate(schema,vector)).toBe(true);
  const {origin,server}=await serveStaticSite(directory),browser=await chromium.launch();
  try{
    const context=await browser.newContext(),page=await context.newPage();
    page.setDefaultTimeout(5000);
    const requested:URL[]=[];
    page.on("request",request=>requested.push(new URL(request.url())));
    await page.goto(origin);
    await context.setOffline(true);
    await page.waitForFunction(()=>navigator.onLine===false);
    expect(await page.locator("#language").inputValue()).toBe("");
    await page.locator("#language").selectOption(vector.language);
    await page.getByText(vector.waiting,{exact:true}).waitFor();
    const attemptedWhileOffline=requested.filter(url=>url.pathname==="/app.js").length;
    expect(attemptedWhileOffline).toBeLessThanOrEqual(1);
    expect(await page.locator("#editor").isVisible()).toBe(false);
    await context.setOffline(false);
    await page.getByRole("button",{name:vector.sample,exact:true}).waitFor();
    expect(requested.filter(url=>url.pathname==="/app.js")).toHaveLength(attemptedWhileOffline+1);
    expect(await page.locator("html").getAttribute("lang")).toBe(vector.language);
    expect(await page.locator("#loader-status").textContent()).toBe("");
  }finally{await browser.close();await closeStaticSite(server);}
},20000);

test("retry recovers a transient failure in the editor shared module",async()=>{
  const {origin,server}=await serveStaticSite(directory),browser=await chromium.launch();
  try{
    const page=await browser.newPage();
    page.setDefaultTimeout(5000);
    let rejected=0,successful=0,reloads=0;
    page.on("framenavigated",frame=>{if(frame===page.mainFrame())reloads++;});
    await page.route(url=>/^\/ifc-chunk-[a-z0-9]+[.]js$/u.test(url.pathname),async route=>{
      if(rejected===0){rejected++;await route.abort("connectionreset");}
      else{successful++;await route.continue();}
    });
    await page.goto(origin+"/?view=chooser#edit");
    await page.locator("#language").selectOption(vector.language);
    const retry=page.getByRole("button",{name:vector.retry,exact:true});
    await retry.click();
    await page.getByRole("button",{name:vector.sample,exact:true}).waitFor();
    expect([rejected,successful]).toEqual([1,1]);
    expect(reloads).toBeLessThanOrEqual(2);
    expect(new URL(page.url()).search).toBe("?view=chooser");
    expect(new URL(page.url()).hash).toBe("#edit");
    expect(await page.locator("html").getAttribute("lang")).toBe(vector.language);
  }finally{await browser.close();await closeStaticSite(server);}
},20000);

test("reconnection during an outstanding module request is not lost",async()=>{
  const {origin,server}=await serveStaticSite(directory),browser=await chromium.launch();
  const first=Promise.withResolvers<void>(),failFirst=Promise.withResolvers<void>();
  try{
    const context=await browser.newContext(),page=await context.newPage();
    page.setDefaultTimeout(5000);
    let attempts=0;
    await page.route(url=>url.pathname==="/app.js",async route=>{
      if(++attempts>1){await route.continue();return;}
      first.resolve();
      await failFirst.promise;
      await route.abort("connectionreset");
    });
    await page.addInitScript(()=>window.addEventListener("online",()=>document.documentElement.dataset.onlineSeen="yes"));
    await page.goto(origin);
    await page.locator("#language").selectOption(vector.language);
    await first.promise;
    await context.setOffline(true);
    await page.waitForFunction(()=>navigator.onLine===false);
    await context.setOffline(false);
    await page.waitForFunction(()=>navigator.onLine&&document.documentElement.dataset.onlineSeen==="yes");
    expect(attempts).toBe(1);
    expect(await page.locator("#loader-status").textContent()).toBe("IFC-Editor wird geladen");
    failFirst.resolve();
    await page.getByRole("button",{name:vector.sample,exact:true}).waitFor();
    expect(attempts).toBe(2);
    expect(await page.locator("#loader-status").textContent()).toBe("");
  }finally{failFirst.resolve();await browser.close();await closeStaticSite(server);}
},20000);

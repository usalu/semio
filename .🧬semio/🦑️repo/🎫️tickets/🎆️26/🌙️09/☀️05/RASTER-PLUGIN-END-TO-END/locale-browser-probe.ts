import { chromium } from "playwright";
import { dismissIntroduction, seatLocale } from "@semio-tech/framework-os-dev/testing/program-matrix";
const browser = await chromium.launch({headless:false,args:["--enable-unsafe-webgpu","--ignore-gpu-blocklist"]});
try {
 const context = await browser.newContext({viewport:{width:1600,height:1050},locale:"en-US"}); const page = await context.newPage();
 await page.goto("http://localhost:6167/",{waitUntil:"domcontentloaded"});
 await page.waitForFunction(()=>document.querySelector("[data-semio-os-ready],[data-semio-os-error]"),null,{timeout:180000});
 console.log("errors",await page.locator("[data-semio-os-error]").allTextContents());
 await dismissIntroduction(page); await seatLocale(page,"en");
 await page.locator("canvas").first().waitFor({state:"visible",timeout:180000});
 console.log("EN",(await page.locator("body").innerText()).slice(0,10000));
 console.log("BUTTONS",JSON.stringify(await page.locator("button:visible").evaluateAll(es=>es.map(e=>({text:e.innerText,aria:e.getAttribute("aria-label"),title:e.getAttribute("title")})))));
 await seatLocale(page,"de");
 await page.getByRole("button",{name:"Werkzeug",exact:true}).click(); console.log("TOOLS",(await page.locator("body").innerText())); console.log("TOOLBUTTONS",JSON.stringify(await page.locator("button:visible").evaluateAll(es=>es.map(e=>({text:e.innerText,aria:e.getAttribute("aria-label"),title:e.getAttribute("title")}))))); for (const key of ["b","g","w"]) { await page.keyboard.press(key); await page.waitForTimeout(500); console.log("KEY",key,(await page.locator("body").innerText())); } console.log("DE",(await page.locator("body").innerText()).slice(0,10000));
 console.log("BUTTONSDE",JSON.stringify(await page.locator("button:visible").evaluateAll(es=>es.map(e=>({text:e.innerText,aria:e.getAttribute("aria-label"),title:e.getAttribute("title")})))));
} finally { await browser.close(); }

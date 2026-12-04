import {chromium} from "playwright";
import {dismissIntroduction, seatLocale} from "@semio-tech/framework-os-dev/testing/program-matrix";
const browser=await chromium.launch({headless:true,...(process.env.RASTER_FULL_CHROMIUM === "1" ? {executablePath:chromium.executablePath()} : {}),args:["--enable-unsafe-webgpu","--ignore-gpu-blocklist"]});
browser.on("disconnected",()=>console.log("BROWSER_DISCONNECTED"));
const context=await browser.newContext({viewport:{width:1600,height:1050},locale:"en-US"});
const page=await context.newPage();
page.on("crash",()=>console.log("PAGE_CRASH"));
page.on("close",()=>console.log("PAGE_CLOSED"));
page.on("pageerror",e=>console.log("PAGE_ERROR",e.message));
try { await page.goto("http://127.0.0.1:6060/?plugin=raster",{waitUntil:"domcontentloaded"}); await page.waitForSelector("[data-semio-os-ready],[data-semio-os-error]",{timeout:120000,state:"attached"}); console.log("SHELL_READY"); await dismissIntroduction(page); console.log("INTRO_DONE"); await seatLocale(page,"en"); console.log("LOCALE_DONE"); } catch(e) { console.log("FAILED",String(e)); process.exitCode=1; } finally { await browser.close().catch(()=>{}); }

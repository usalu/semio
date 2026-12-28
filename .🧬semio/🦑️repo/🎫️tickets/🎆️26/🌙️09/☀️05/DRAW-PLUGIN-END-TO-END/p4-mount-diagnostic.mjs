import { chromium } from "playwright";
import { writeFile } from "node:fs/promises";
const browser = await chromium.launch({ channel: "chrome", headless: true, args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--enable-unsafe-webgpu"] });
try {
 const page = await browser.newPage({ locale: "en", viewport: {width:320,height:844}, isMobile:true, hasTouch:true });
 const errors = [], failed = [];
 page.on("pageerror", error => errors.push(String(error.stack ?? error)));
 page.on("console", message => { if (message.type() === "error") errors.push(message.text()); });
 page.on("response", response => { if (response.status() >= 400) failed.push({url:response.url(),status:response.status()}); });
 await page.goto("http://127.0.0.1:6081/", { waitUntil: "domcontentloaded" });
 await page.waitForTimeout(15000);
 const state = await page.evaluate(() => ({ready:document.documentElement.dataset.semioOsReady,error:document.documentElement.dataset.semioOsError,text:document.body.innerText.slice(0,6000), canvases:document.querySelectorAll("canvas").length}));
 const result = {state,errors,failed};
 await writeFile(new URL("./🗑️generated/p4-mount-diagnostic.json",import.meta.url),JSON.stringify(result,null,2));
 await page.screenshot({path:new URL("./🗑️generated/p4-mount-diagnostic.png",import.meta.url).pathname});
 console.log(JSON.stringify(result,null,2));
} finally { await browser.close(); }

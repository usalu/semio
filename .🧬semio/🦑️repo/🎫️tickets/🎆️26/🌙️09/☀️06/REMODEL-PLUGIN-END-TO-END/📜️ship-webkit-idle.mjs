/** ⏳️ Control for the WebKit run: keeps the opened app idle and reports when its process ends. Usage: node ship-webkit-idle.mjs <url> <seconds> */
import { createRequire } from "node:module";
const { webkit } = createRequire("/Users/ueli/Documents/semio/package.json")("@playwright/test");
const [url, seconds] = process.argv.slice(2), browser = await webkit.launch(), page = await browser.newPage(), started = Date.now();
let ended = "";
page.on("crash", () => { ended = `ended after ${((Date.now() - started) / 1000).toFixed(1)} s`; });
await page.goto(url);
while (!ended && Date.now() - started < seconds * 1000) await new Promise(done => setTimeout(done, 500));
console.log(url, ended || `alive after ${seconds} s`);
await browser.close();

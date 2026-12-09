/** 🌡️ Boots the app, waits, samples the CPU time of this browser's processes twice via CDP SystemInfo. */
import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { sleep } from "./lib.mjs";
const browser = await chromium.launch(); const page = await (await browser.newContext()).newPage();
await page.goto(APPS[process.argv[2] ?? "2d"].url).catch(() => {});
await sleep(Number(process.argv[3] ?? 40000));
const s = await browser.newBrowserCDPSession();
const sample = async () => Object.fromEntries((await s.send("SystemInfo.getProcessInfo")).processInfo.map(p => [p.id + ":" + p.type, p.cpuTime]));
const a = await sample(); await sleep(5000); const b = await sample();
for (const k of Object.keys(b)) console.log(k, (b[k] - (a[k] ?? 0)).toFixed(2));
await browser.close();

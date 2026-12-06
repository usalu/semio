import { session, fixtures, unfoldActionsRail } from "./journey-kit.ts";
import { chromium } from "playwright";
import { join } from "node:path";

/** 🔬️ Probe: console timeline of one refused insert-text followed by a valid one on the real rail. */
const wait = (ms: number) => new Promise(resolve => setTimeout(resolve, ms));
const browser = await chromium.launch();
const pane = await session(browser, "de-DE", "probe-timeline");
const t0 = Date.now();
const at = () => `${((Date.now() - t0) / 1000).toFixed(1)}s`;
pane.page.on("console", message => { const line = message.text(); if (/stalled|refused|rejected|cancel|error/iu.test(line)) console.log(at(), line.slice(0, 260)); });
await pane.open(join(fixtures, "content.pdf"));
await unfoldActionsRail(pane.page);
await wait(2500);
console.log(at(), "refusing");
await pane.act("insert-text", { page: "99", x: "72", y: "600", text: "X", height: "14" });
console.log(at(), "refused acted");
await wait(3000);
console.log(at(), "inserting");
await pane.act("insert-text", { page: "1", x: "300", y: "600", text: "Alpha Marker", height: "14" });
for (let i = 0; i < 90; i++) { if ((await pane.text()).includes("Text: Alpha Marker")) { console.log(at(), "visible"); break; } await wait(500); }
await browser.close();

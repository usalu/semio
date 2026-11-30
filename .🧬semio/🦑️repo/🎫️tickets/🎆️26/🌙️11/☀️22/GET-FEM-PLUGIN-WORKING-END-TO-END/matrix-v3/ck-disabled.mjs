import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";
const app = { ...APPS[process.argv[2] ?? "2d"] }; const out = new URL("../🗑️generated/checkout/dis", import.meta.url).pathname.slice(1);
const browser = await chromium.launch();
try {
  const x = new Ctx(app, browser, { out, shots: out + "/shots" }); await x.init(); await x.boot(180000);
  console.log("RESULT checkout-without-checkpoint", JSON.stringify(await x.runAction("checkoutCheckpoint", {})));
} finally { await browser.close(); }

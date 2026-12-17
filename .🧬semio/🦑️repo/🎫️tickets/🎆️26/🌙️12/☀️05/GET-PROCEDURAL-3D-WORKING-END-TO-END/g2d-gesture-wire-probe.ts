/** 🔎️ Observes the browser actor transport during one real 2D slider gesture. */
import { launchBrowserV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";
const browser = await launchBrowserV1();
try {
 const page = await browser.newPage({ viewport: {width:1600,height:1000}, locale: "en" });
 await page.addInitScript(() => {
  const inspect = (v: any, seen = new WeakSet()): any => {
   if (v instanceof Uint8Array) return new TextDecoder().decode(v);
   if (!v || typeof v !== "object") return v;
   if (seen.has(v)) return "[cycle]"; seen.add(v);
   if (Array.isArray(v)) return v.map(x => inspect(x, seen));
   return Object.fromEntries(Object.entries(v).map(([k,x]) => [k,inspect(x,seen)]));
  };
  for (const proto of [Worker.prototype, MessagePort.prototype]) {
   const send = proto.postMessage;
   proto.postMessage = function(...args: any[]) { const data = inspect(args[0]); const json = JSON.stringify(data); if (json?.includes("nodeGraphEdit")) console.log("GESTURE_WIRE " + json); return (send as any).apply(this,args); } as any;
  }
 });
 page.on("pageerror", error => console.error("PAGE_ERROR", error.message));
 page.on("console", message => { const text=message.text(); if (/GESTURE_WIRE|actor-poll.terminal|nodeGraphEdit arguments/.test(text)) console.log(text); });
 await page.goto("http://127.0.0.1:6021/");
 await page.locator("[id=\"playground.navbar.fixture\"]").waitFor({timeout:30000}).catch(async e => { console.log("PAGE_BODY", (await page.locator("body").innerText()).slice(0,4000)); throw e; });
 const skip=page.locator("[id=\"ui.introduction.skip\"]"); if(await skip.isVisible()) await skip.click();
 await page.waitForTimeout(10000);
 const slider=page.getByRole("slider", {name: "Number"});
 await slider.waitFor({timeout:90000}); console.log("SLIDER",await slider.getAttribute("aria-valuenow"));
 await slider.press("ArrowRight"); await page.waitForTimeout(8000);
} finally { await browser.close(); }

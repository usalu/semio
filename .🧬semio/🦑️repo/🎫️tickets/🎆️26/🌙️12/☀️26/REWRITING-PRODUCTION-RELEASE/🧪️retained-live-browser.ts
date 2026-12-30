import { chromium } from "playwright";
import { compile } from "tailwindcss";
import { strict as assert } from "node:assert";
const css = (await compile("@tailwind utilities;")).build(["sr-only"]);
const browser = await chromium.launch();
try {
 const page = await browser.newPage();
 await page.setContent(`<style>${css}</style><p class="sr-only" aria-live="polite" data-ui-node-key="neutral.announcement"></p><p id="normal">Normal text</p><button>Scrub</button>`);
 const live = page.locator('[data-ui-node-key="neutral.announcement"]');
 const before = await live.evaluate(e => { (window as any).liveNode = e; const r = e.getBoundingClientRect(); const c = getComputedStyle(e); return {width:r.width,height:r.height,position:c.position,live:e.getAttribute("aria-live"),hidden:e.getAttribute("aria-hidden")}; });
 assert.deepEqual(before, {width:1,height:1,position:"absolute",live:"polite",hidden:null});
 assert.ok(await page.locator("#normal").isVisible());
 const ax = await page.context().newCDPSession(page);
 const initial = await ax.send("Accessibility.getFullAXTree");
 assert.ok(initial.nodes.some((n: any) => n.properties?.some((p: any) => p.name === "live" && p.value.value === "polite")));
 await page.locator("button").evaluate(e => e.addEventListener("click", () => { document.querySelector('[data-ui-node-key="neutral.announcement"]')!.textContent = "Step 0 of 1"; }));
 await page.getByRole("button", { name: "Scrub" }).click();
 assert.equal(await live.textContent(), "Step 0 of 1");
 assert.equal(await live.evaluate(e => e === (window as any).liveNode), true);
 assert.equal(await page.getByRole("button", { name: "Scrub" }).evaluate(e => document.activeElement === e), true);
 const after = await ax.send("Accessibility.getFullAXTree");
 assert.ok(after.nodes.some((n: any) => n.name?.value === "Step 0 of 1" && !n.ignored));
 console.log("Chromium: Tailwind sr-only is out of flow, normal text visible, polite AX node exposed, stable node and focus after update");
} finally { await browser.close(); }

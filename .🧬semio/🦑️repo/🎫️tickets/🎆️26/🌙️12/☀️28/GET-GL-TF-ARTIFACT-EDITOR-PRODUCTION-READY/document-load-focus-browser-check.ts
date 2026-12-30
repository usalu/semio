import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { resolve } from "node:path";
import { chromium } from "playwright";
const base = resolve(import.meta.dir);
const bundle = await Bun.build({ entrypoints: [resolve(base, "document-load-focus-browser.tsx")], target: "browser", plugins: [{ name: "unrelated-pdf-worker", setup(builder) { builder.onResolve({ filter: /pdf\.worker\.min\.mjs\?url$/ }, () => ({ path: "worker", namespace: "pdf-placeholder" })); builder.onLoad({ filter: /.*/, namespace: "pdf-placeholder" }, () => ({ contents: "export default \"unused\";", loader: "js" })); } }] });
assert.ok(bundle.success, bundle.logs.join("\n"));
const js = await bundle.outputs[0]!.text();
const browser = await chromium.launch({ headless: true, channel: existsSync(chromium.executablePath()) ? undefined : "chrome" });
try {
 const page = await browser.newPage(); const errors: string[] = [];
 page.on("pageerror", e => errors.push(e.message));
 await page.route("https://focus-test.invalid/**", async route => { const script = new URL(route.request().url()).pathname === "/app.js"; await route.fulfill({ contentType: script ? "text/javascript" : "text/html", body: script ? js : '<!doctype html><div id="shell" data-shell-id="one"><button id="before">Before</button><div id="mount"></div><button id="after">After</button></div><script type="module" src="/app.js"></script>' }); });
 await page.goto("https://focus-test.invalid/"); await page.waitForFunction(() => typeof (window as any).start === "function");
 await page.locator("#before").focus(); await page.evaluate(() => (window as any).start());
 const cancel = page.locator("[data-operation-handoff] button"); await cancel.waitFor(); await cancel.focus(); await cancel.click();
 assert.equal(await cancel.getAttribute("aria-disabled"), "true");
 assert.equal(await cancel.evaluate(el => document.activeElement === el), true);
 assert.equal(await page.evaluate(() => (window as any).owner.signal.aborted), true);
 await cancel.click({force:true}); await page.evaluate(() => (window as any).finish());
 await cancel.waitFor({state:"detached"});
 assert.equal(await page.locator("#before").evaluate(el => document.activeElement === el), true);
 assert.deepEqual(errors, []); console.log("Chrome: held cancellation kept focus; settlement restored same-shell focus.");
} finally { await browser.close(); }

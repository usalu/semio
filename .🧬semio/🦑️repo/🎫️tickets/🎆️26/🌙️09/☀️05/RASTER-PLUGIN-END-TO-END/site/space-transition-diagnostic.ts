/** 🔬️ Traces one rapid Space gesture against a packed candidate without editing its files. */
import assert from "node:assert/strict";
import { readdir, readFile } from "node:fs/promises";
import { resolve, join } from "node:path";
import { chromium } from "playwright";
import { dismissIntroduction } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🎛️ui.ts";
import { serveStaticSite } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { artifactLayer, browserArgs } from "../🔬️raster-check-driver.ts";
import { emptyExample } from "./raster-release-browser.ts";
import { PNG_EXPORT_EXECUTE_SELECTOR } from "./raster-export-control.ts";

const root = resolve(process.argv[2] ?? "");
if (!process.argv[2]) throw new Error("Provide the packed site");
const candidates = (await readdir(join(root, "assets"))).filter(name => /^chunk-.*\.js$/u.test(name));
const down = 'if(st.code==="Space"&&!st.ctrlKey&&!st.metaKey&&!st.altKey){st.preventDefault(),!st.repeat&&!Yn.current&&(Yn.current=!0,kr.current=wd(L)?{claimed:!1,utility:s,layer:Kt?.id,target:f,version:ue()}:null);return}';
const up = 'const Dt=kr.current;kr.current=null,Dt&&!Dt.claimed&&Dt.utility===s&&Dt.layer===Kt?.id&&Dt.target===f&&Dt.version===ue()&&Pc(st)';
const hostDown = 'onKeyDownCapture:je=>{je.target instanceof HTMLElement&&je.target.hasAttribute("data-pixel-editing")&&(je.key==="Enter"||je.key===" ")&&!je.ctrlKey&&!je.metaKey&&!je.altKey&&R(je,!0)}';
const hostUp = 'onKeyUpCapture:je=>{je.target instanceof HTMLElement&&je.target.hasAttribute("data-pixel-editing")&&je.code==="Space"&&R(je,!1)}';
let name = "", script = "";
for (const candidate of candidates) {
  const contents = await readFile(join(root, "assets", candidate), "utf8");
  if ([down, up, hostDown, hostUp].every(anchor => contents.includes(anchor))) { name = candidate; script = contents; break; }
}
assert.ok(name, "Packed Space trace anchors not found");
script = script.replace(down, 'if(st.code==="Space"&&!st.ctrlKey&&!st.metaKey&&!st.altKey){console.warn("[SPACE-DOWN]",JSON.stringify({utility:s,tool:L,layer:Kt?.id,target:f,version:ue(),held:Yn.current,repeat:st.repeat,trusted:st.nativeEvent.isTrusted}));st.preventDefault(),!st.repeat&&!Yn.current&&(Yn.current=!0,kr.current=wd(L)?{claimed:!1,utility:s,layer:Kt?.id,target:f,version:ue()}:null);return}');
script = script.replace(up, 'const Dt=kr.current;console.warn("[SPACE-UP]",JSON.stringify({tap:Dt,utility:s,tool:L,layer:Kt?.id,target:f,version:ue(),trusted:st.nativeEvent.isTrusted}));kr.current=null,Dt&&!Dt.claimed&&Dt.utility===s&&Dt.layer===Kt?.id&&Dt.target===f&&Dt.version===ue()&&Pc(st)');
script = script.replace(hostDown, 'onKeyDownCapture:je=>{if(je.target instanceof HTMLElement&&je.target.hasAttribute("data-pixel-editing")&&(je.key==="Enter"||je.key===" ")&&!je.ctrlKey&&!je.metaKey&&!je.altKey){const z=b();R(je,!0);console.warn("[SPACE-CAP-DOWN]",JSON.stringify({key:je.key,trusted:je.nativeEvent.isTrusted,blocked:z.blocked,utility:z.utility,tool:z.tool,held:je.isPropagationStopped()}))}}');
script = script.replace(hostUp, 'onKeyUpCapture:je=>{if(je.target instanceof HTMLElement&&je.target.hasAttribute("data-pixel-editing")&&je.code==="Space"){const z=b();R(je,!1);console.warn("[SPACE-CAP-UP]",JSON.stringify({trusted:je.nativeEvent.isTrusted,blocked:z.blocked,utility:z.utility,tool:z.tool,held:je.isPropagationStopped()}))}}');
const { server, origin } = await serveStaticSite(root);
const browser = await chromium.launch({ headless: true, args: [...browserArgs, "--js-flags=--max-old-space-size=512 --max-semi-space-size=8"] });
try {
  const context = await browser.newContext({ locale: "en-US", viewport: { width: 1600, height: 1050 } });
  try {
    await context.addInitScript({ path: resolve(import.meta.dirname, "acceptance-harness.js") });
    const page = await context.newPage();
    await page.route(`**/assets/${name}`, route => route.fulfill({ status: 200, contentType: "text/javascript", body: script }));
    page.on("console", message => { if (/\[SPACE-|refus|trap|panic/iu.test(message.text())) console.log(message.text().slice(0, 1200)); });
    page.on("pageerror", error => console.log("PAGE ERROR", error.message));
    await page.goto(origin, { waitUntil: "commit", timeout: 60_000 });
    await (await page.waitForFunction(() => document.querySelector("[data-semio-os-ready],[data-semio-os-error]"), undefined, { timeout: 60_000 })).dispose();
    await dismissIntroduction(page);
    await emptyExample(page);
    const selector = '[data-surface-id$=":raster-composite"]', surface = page.locator(selector).first();
    const keys = async () => (JSON.parse(await surface.getAttribute("data-layers-json") ?? "[]") as { imageKey?: string }[]).flatMap(row => row.imageKey ? [row.imageKey] : []);
    const initial = await keys();
    assert.match(String(await page.evaluate('window.__h.importImage(128, 128, "image/png")')), /^fed p128x128\.png /u);
    await page.waitForFunction(({ selector, initial }) => JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]").some((row: { imageKey?: string }) => row.imageKey && !initial.includes(row.imageKey)), { selector, initial }, { timeout: 60_000 });
    const imported = await artifactLayer(page, "Imported Image");
    await imported.row.press("Enter");
    await imported.row.and(page.getByRole("treeitem", { selected: true })).waitFor({ timeout: 60_000 });
    await imported.panel.click();
    const editor = surface.getByRole("application", { name: "Image editor", exact: true });
    await editor.focus(); await page.keyboard.press("e");
    await surface.and(page.locator('[data-scene-utility="paintEraser"]:not([data-tool-transition])')).waitFor({ timeout: 60_000 });
    await page.evaluate("window.__h.out.length = 0");
    const file = page.getByRole("menubar").getByRole("menuitem", { name: "File", exact: true });
    if (await file.getAttribute("aria-expanded") !== "true") await file.click();
    await page.getByRole("menu").getByRole("menuitem", { name: /\bExport PNG\b/u }).first().click();
    await page.locator(PNG_EXPORT_EXECUTE_SELECTOR).filter({ visible: true }).first().click({ timeout: 60_000 });
    await page.waitForFunction("!!window.__h.exported(window.__h.out, 0, 'PNG')", undefined, { timeout: 60_000 });
    const before = await keys();
    await editor.focus(); await page.keyboard.press("b"); await page.keyboard.press("Space");
    const changed = await page.waitForFunction(({ selector, before }) => JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "[]").some((row: { imageKey?: string }) => row.imageKey && !before.includes(row.imageKey)), { selector, before }, { timeout: 20_000 }).then(() => true, () => false);
    console.log("SPACE RESULT", JSON.stringify({ changed, before, after: await keys(), utility: await surface.getAttribute("data-scene-utility"), pending: await surface.getAttribute("data-tool-transition"), notices: await page.locator('[data-notice-code],[role="alert"]').allTextContents() }));
  } finally { await context.close(); }
} finally { await browser.close(); server.closeAllConnections(); server.close(); }

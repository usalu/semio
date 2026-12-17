/** 🖱️ Tree click trace: clicks two Artifact tree rows in turn (plain, then ctrl, then plain) and prints the selection after each, plus the interaction intents on the wire.
 * Usage: bun claude-layout-tree-click-trace.mjs   (env: SEMIO_PROBE_URL, PLAYWRIGHT_BROWSERS_PATH)
 */
import { chromium } from "playwright";

const url = process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:60001/?plugin=layout";
const browser = await chromium.launch({ channel: "chromium", headless: true, args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", "--enable-unsafe-swiftshader"] });
const page = await (await browser.newContext({ viewport: { width: 1600, height: 1000 } })).newPage();
page.on("console", (m) => { if (/CLAUDE-PRESENCE|refused|panic/i.test(m.text())) console.log(`page.${m.type()} ${m.text().slice(0, 300)}`); });
page.on("crash", () => console.log("PAGE CRASH")); page.on("close", () => console.log("PAGE CLOSE")); page.on("pageerror", (e) => console.log("pageerror", String(e).slice(0, 300))); browser.on("disconnected", () => console.log("BROWSER DISCONNECTED"));
const moduleUrls = [];
page.on("request", (r) => { if (/UiDocumentStore\/%F0%9F%9F%A6%EF%B8%8F\.tsx$|element-host-registry\/%F0%9F%9F%A6%EF%B8%8F\.ts$/.test(r.url())) moduleUrls.push(r.url()); });
await page.addInitScript(() => {
  const seen = (m) => { try { const t = typeof m === "string" ? m : JSON.stringify(m, (k, v) => (v instanceof ArrayBuffer || ArrayBuffer.isView(v) ? `[bin ${v.byteLength}]` : v)); if (/interactionSelect|clearSelection/.test(t)) console.log("WIRE " + t.slice(0, 600)); } catch {} };
  const post = Worker.prototype.postMessage;
  Worker.prototype.postMessage = function (m, ...r) { seen(m); return post.call(this, m, ...r); };
});
await page.goto(url, { waitUntil: "domcontentloaded" });
await page.waitForTimeout(8000);
const selected = () => page.evaluate(() => [...document.querySelectorAll('[role="treeitem"]')].filter((e) => e.getAttribute("aria-selected") === "true").map((e) => e.id.replace(/^[^/]*\//, "")));
await page.locator('[data-tab-id="framework.panel.artifact"]:visible').first().click({ force: true }).catch(() => {});
await page.waitForTimeout(1500);
const guestPresence = () => page.evaluate(async (urls) => {
  const out = [];
  for (const url of urls) {
    const m = await import(url);
    out.push({ url: url.slice(-70), guest: m.guestPresenceTableV1 ? [...m.guestPresenceTableV1().byKey].map(([k, v]) => `${k}:${v.selected ? "S" : ""}${v.hovered ? "H" : ""}`) : "n/a", leftover: m.leftoverSelectionOverlayV1 ? (m.leftoverSelectionOverlayV1()?.ids ?? null) : "n/a" });
  }
  return out;
}, moduleUrls).catch((e) => String(e).slice(0, 200));
const row = (id) => page.locator(`[role="treeitem"][id$="/${id}"]`).first();
const sequence = (process.env.SEMIO_CLICKS ?? "frame-1,frame-text-1,frame-image-1,frame-1,frame-image-1:Meta,frame-text-1:Meta,frame-1:Shift").split(",").map((entry) => { const [id, modifier] = entry.split(":"); return [`${modifier ?? "plain"} ${id}`, id, modifier ? [modifier] : []]; });
for (const [label, id, modifiers] of sequence) {
  await row(id).click({ force: true, modifiers });
  await page.waitForTimeout(3000);
  console.log("inspector", JSON.stringify(await page.evaluate(() => [...new Set([...document.querySelectorAll('[id^="panel:framework.panel.inspection/"]')].map((e) => e.id.replace("panel:framework.panel.inspection/", "")).filter((id) => /selected|frame/i.test(id) && !/\/.*\//.test(id)).map((id) => id.replace(/\.(x|y|width|height|rotation).*$/, "")))].slice(0, 14))), await page.evaluate(() => [...document.querySelectorAll('[id$="layout-play-inspector.selected-count"]')].map((e) => (e.innerText || "").replace(/\s+/g, " ").trim())));
  if (false) console.log("selected-count", JSON.stringify(await page.evaluate(() => [...document.querySelectorAll('[id$="layout-play-inspector.selected-count"]')].map((e) => (e.innerText || "").replace(/\s+/g, " ").trim()))));
  const probe = await guestPresence();
  console.log(label.padEnd(22), "tree", JSON.stringify(await selected()), "guest-marks", JSON.stringify(probe.find((e) => Array.isArray(e.guest))?.guest), "selection", JSON.stringify(probe.find((e) => Array.isArray(e.leftover))?.leftover));
}
await browser.close();

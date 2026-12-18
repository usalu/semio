import { open, sleep } from "./lib.mjs";
const s = await open("desktop", { network: false, cpu: 4 });
const { page } = s;
await s.goto();
await page.waitForSelector("[data-layered-overview]", { state: "attached", timeout: 120000 });
await sleep(6000);
const skip = page.getByRole("button", { name: /Überspringen/u });
if (await skip.count()) { await skip.first().click().catch(() => {}); await sleep(800); }
await page.evaluate(() => {
  window.__mut = new Map(); window.__scroll = 0; window.__trans = new Map();
  const key = (e) => e.tagName.toLowerCase() + (e.getAttribute("data-layered-strip") !== null ? "[strip]" : e.getAttribute("data-layered-veil") !== null ? "[veil]" : e.getAttribute("data-layered-cell") !== null ? "[cell]" : e.className && typeof e.className === "string" ? "." + e.className.split(" ").slice(0, 2).join(".") : "");
  window.__samples = []; new MutationObserver((rs) => { for (const r of rs) if (r.attributeName === "style" && window.__samples.length < 400 && !(r.target instanceof SVGElement)) window.__samples.push(key(r.target) + " | " + (r.oldValue ?? "").slice(0, 160) + " => " + (r.target.getAttribute("style") ?? "").slice(0, 160)); for (const r of rs) { const k = r.type + ":" + (r.attributeName ?? "") + " " + key(r.target); window.__mut.set(k, (window.__mut.get(k) ?? 0) + 1); } }).observe(document.body, { subtree: true, attributes: true, childList: true, characterData: true, attributeOldValue: true });
  document.addEventListener("scroll", () => window.__scroll++, true);
  for (const t of ["transitionrun", "animationstart"]) document.addEventListener(t, (e) => { const k = t + ":" + (e.propertyName ?? e.animationName) + " " + key(e.target); window.__trans.set(k, (window.__trans.get(k) ?? 0) + 1); }, true);
});
const vp = page.viewportSize();
for (let r = 0; r < 2; r++) { for (let i = 0; i <= 40; i++) { await page.mouse.move(vp.width * (0.1 + 0.8 * i / 40), vp.height / 2); await sleep(8); } }
console.log((await page.evaluate(() => { const seen = new Set(); return window.__samples.filter((x) => { const k = x.split(" | ")[0]; if (seen.has(k) && seen.size > 6) return false; seen.add(k); return true; }).slice(0, 14).join("\n"); })));
console.log(JSON.stringify(await page.evaluate(() => ({ mut: [...window.__mut].sort((a, b) => b[1] - a[1]).filter((e) => e[0].startsWith("childList")).slice(0, 15), scroll: window.__scroll, trans: [...window.__trans].sort((a, b) => b[1] - a[1]).slice(0, 10), motion: document.querySelectorAll("[data-shared-border-pending]").length })), null, 1));
await s.browser.close();

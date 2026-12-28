/** 🔇️ Triggers the stall watch's refusal once for real: the page holds back every `turn` message to its program workers, so
 * the guest returns no turn, then lets them through again. Nothing is shortened in the product; the run waits the full
 * bound. Run: TRIAL_LIB=<…/walk/lib.mjs> [TRIAL_URL=…] node silent-guest.mjs <en|de> */
import { pathToFileURL } from "node:url";
const L = await import(pathToFileURL(process.env.TRIAL_LIB).href);
const locale = process.argv[2] ?? "en";
const context = await L.open(`silent-${locale}`, true, locale);
await context.addInitScript(() => {
  const post = Worker.prototype.postMessage, held = [];
  Worker.prototype.postMessage = function (message, ...rest) {
    if (window.__hold && message?.kind === "turn") { held.push([this, message, rest]); return; }
    return post.call(this, message, ...rest);
  };
  window.__release = () => { window.__hold = false; const count = held.length; for (const [worker, message, rest] of held.splice(0)) post.call(worker, message, ...rest); return count; };
});
const page = await L.visit(context, locale);
let zero = Date.now();
const stamp = () => `+${((Date.now() - zero) / 1000).toFixed(0)}s`;
page.on("console", m => { if (/os-shell|refused|stall/.test(m.text())) console.log(`  ${stamp()} console: ${m.text().slice(0, 260)}`); });
const banners = () => page.evaluate(() => [...document.querySelectorAll('[data-semio-transient-notice],[data-semio-command-stall]')].map(e => e.textContent).join(" || "));
const watch = async (seconds, name) => {
  let last = "";
  for (let i = 0; i < seconds; i++) {
    const now = (await banners()).replace(/\d+ s\b/, "… s");
    if (now !== last) { console.log(`  ${stamp()} ${name}: ${now || "(no banner)"}`); last = now; if (now) await page.screenshot({ path: `${L.out}silent-${locale}-${name}-${i}.png` }); }
    await page.waitForTimeout(1000);
  }
};
await L.draw(page, "r", [0.15, 0.15], [0.3, 0.3]); await L.saved(page); await page.waitForTimeout(1500);
console.log("before", await L.layers(page), "layer(s)");
await page.evaluate(() => { window.__hold = true; }); zero = Date.now();
await L.draw(page, "o", [0.45, 0.45], [0.6, 0.6]);
await watch(80, "first");
await L.draw(page, "r", [0.65, 0.65], [0.8, 0.8]);
await watch(20, "second");
console.log(`  ${stamp()} released ${await page.evaluate(() => window.__release())} held turn message(s)`);
await watch(15, "released");
console.log("after release", await L.layers(page), "layer(s)");
await L.draw(page, "o", [0.2, 0.65], [0.35, 0.8]); await page.waitForTimeout(4000);
console.log("after", await L.layers(page), "layer(s)", await L.saveState(page));
await page.screenshot({ path: `${L.out}silent-${locale}-end.png` });
L.finish(); await context.close();

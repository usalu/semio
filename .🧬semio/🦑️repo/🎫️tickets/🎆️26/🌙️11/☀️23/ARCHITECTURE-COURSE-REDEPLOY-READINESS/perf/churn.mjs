/** 🌀️ Counts what keeps changing on the home screen after the load settles: DOM mutations by target and attribute, running CSS animations and transitions, over a few seconds at 4x CPU. Usage: node churn.mjs [profile] [origin] [seconds] */
import { open, sleep } from "./lib.mjs";
const s = await open(process.argv[2] ?? "mobile", { origin: process.argv[3] ?? "http://127.0.0.1:6066", network: false, cpu: 4 });
const { page } = s;
await s.goto();
await page.waitForFunction(() => document.querySelector("[data-layered-overview] [data-layered-card]"), null, { timeout: 120000, polling: 500 });
await sleep(4000);
const r = await page.evaluate(async (seconds) => {
  const counts = new Map();
  const name = (n) => { const e = n instanceof Element ? n : n.parentElement; return e ? `${e.tagName.toLowerCase()}${e.className && typeof e.className === "string" ? "." + e.className.split(" ").slice(0, 2).join(".") : ""}` : "?"; };
  const mo = new MutationObserver((list) => { for (const m of list) { const k = `${m.type}:${m.attributeName ?? ""} ${name(m.target)}`; counts.set(k, (counts.get(k) ?? 0) + 1); } });
  mo.observe(document, { subtree: true, attributes: true, childList: true, characterData: true });
  const rafs = [];
  const anims = document.getAnimations().map((a) => `${a.constructor.name}:${a.animationName ?? a.transitionProperty ?? ""}:${a.playState}:${name(a.effect?.target ?? document.body)}`);
  const lay = [];
  let last = performance.now();
  const tick = () => { const n = performance.now(); rafs.push(n - last); last = n; requestAnimationFrame(tick); };
  requestAnimationFrame(tick);
  await new Promise((r) => setTimeout(r, seconds * 1000));
  mo.disconnect();
  return { mutations: [...counts].sort((a, b) => b[1] - a[1]).slice(0, 12), animations: anims.slice(0, 20), frames: rafs.length, longFrames: rafs.filter((d) => d > 50).length };
}, Number(process.argv[4] ?? 4));
console.log(JSON.stringify(r, null, 1));
await s.browser.close();

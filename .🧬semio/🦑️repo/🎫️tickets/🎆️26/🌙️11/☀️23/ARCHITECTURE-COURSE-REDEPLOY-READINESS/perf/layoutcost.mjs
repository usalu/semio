/** 🧮️ Cumulative layout and style-recalculation time of a cold load, plus how many overview tiles skip their content. Usage: node layoutcost.mjs <profile> <origin> [introduced] */
import { open, sleep } from "./lib.mjs";
const [profile = "mobile", origin = "http://127.0.0.1:6066", intro = ""] = process.argv.slice(2);
const out = [];
for (let i = 0; i < 3; i++) {
  const s = await open(profile, { origin, cpu: Number(process.env.PERF_CPU ?? 4) });
  if (intro) await s.page.addInitScript(() => localStorage.setItem("semio.course.architecture.introduced", "true"));
  await s.goto();
  await sleep(4500);
  const m = Object.fromEntries((await s.cdp.send("Performance.getMetrics")).metrics.map((x) => [x.name, x.value]));
  const skipped = await s.page.evaluate(() => [...document.querySelectorAll(".course-tile")].map((t) => getComputedStyle(t).contentVisibility + ":" + t.querySelector("*").checkVisibility({ contentVisibilityAuto: true }) + ":" + Math.round(t.getBoundingClientRect().top)).join(" "));
  out.push({ layoutMs: Math.round(m.LayoutDuration * 1000), styleMs: Math.round(m.RecalcStyleDuration * 1000), layouts: m.LayoutCount, styles: m.RecalcStyleCount, nodes: m.Nodes, skipped });
  await s.browser.close();
}
for (const o of out) console.log(JSON.stringify(o));

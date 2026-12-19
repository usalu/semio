/** 🃏️ Lists the overview cards of the home with their box and subtree size. Usage: node cards.mjs <profile> <origin> [introduced] */
import { open, sleep } from "./lib.mjs";
const [profile = "mobile", origin = "http://127.0.0.1:6066", intro = ""] = process.argv.slice(2);
const s = await open(profile, { origin, cpu: 1 });
if (intro) await s.page.addInitScript(() => localStorage.setItem("semio.course.architecture.introduced", "true"));
await s.goto();
await sleep(4000);
console.log(JSON.stringify(await s.page.evaluate(() => ({ vh: innerHeight, vw: innerWidth, cards: [...document.querySelectorAll("[data-overview-card]")].map((c) => { const r = c.getBoundingClientRect(); return { id: c.getAttribute("data-overview-card") || c.className.slice(0, 30), top: Math.round(r.top), h: Math.round(r.height), w: Math.round(r.width), nodes: c.querySelectorAll("*").length, depth: !!c.parentElement.closest("[data-overview-card]") }; }), total: document.querySelectorAll("*").length })), null, 0));
await s.browser.close();

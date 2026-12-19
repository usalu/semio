import { open, sleep } from "./lib.mjs";
const s = await open("mobile", { origin: process.argv[2] ?? "http://127.0.0.1:6066", cpu: 1, network: false });
await s.page.addInitScript(() => localStorage.setItem("semio.course.architecture.introduced", "true"));
await s.page.addInitScript(() => { window.__cv = []; document.addEventListener("contentvisibilityautostatechange", (e) => window.__cv.push([Math.round(performance.now()), e.target.className.toString().slice(-12), e.skipped]), true); });
await s.goto();
await sleep(3500);
console.log(JSON.stringify(await s.page.evaluate(() => ({ cv: window.__cv, deep: [...document.querySelectorAll(".course-tile")].map((t) => { const d = t.querySelectorAll("*"); const last = d[d.length - 1]; return Math.round(last.getBoundingClientRect().height) + "/" + d.length; }) })), null, 0));
console.log(JSON.stringify(await s.page.evaluate(() => { const t = [...document.querySelectorAll(".course-tile")].at(-1); const out = []; for (let e = t; e; e = e.parentElement) { const c = getComputedStyle(e), r = e.getBoundingClientRect(); out.push([e.tagName, (e.getAttribute("data-slot") || e.className.toString()).slice(0, 36), Math.round(r.top), Math.round(r.height), c.overflowY, c.contentVisibility, c.transform !== "none" ? "T" : "", c.position].join("|")); } return out; }), null, 1));
await s.browser.close();

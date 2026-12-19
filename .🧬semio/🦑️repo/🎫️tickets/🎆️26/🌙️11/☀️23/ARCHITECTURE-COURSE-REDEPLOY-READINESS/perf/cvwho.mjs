import { open, sleep } from "./lib.mjs";
const s = await open("mobile", { origin: process.argv[2] ?? "http://127.0.0.1:6066", cpu: 1, network: false });
await s.page.addInitScript(() => {
  localStorage.setItem("semio.course.architecture.introduced", "true");
  localStorage.setItem("semio.course.architecture.preferences", JSON.stringify({ pets: "off", petsChosen: true }));
  window.__who = new Map();
  const note = (api, el) => {
    if (!(el instanceof Element)) return;
    const tile = el.closest?.(".course-tile");
    if (!tile || tile === el) return;
    const stack = (new Error().stack || "").split("\n").slice(2, 5).map((l) => l.replace(/.*\/assets\//, "").replace(/\)$/, "")).join(" < ");
    const key = api + " " + stack;
    window.__who.set(key, (window.__who.get(key) ?? 0) + 1);
  };
  for (const api of ["getBoundingClientRect", "getClientRects", "scrollIntoView", "focus"]) { const o = Element.prototype[api]; Element.prototype[api] = function (...a) { note(api, this); return o.apply(this, a); }; }
  for (const api of ["offsetTop", "offsetWidth", "offsetHeight", "offsetLeft", "clientWidth", "clientHeight", "scrollWidth", "scrollHeight"]) { const d = Object.getOwnPropertyDescriptor(HTMLElement.prototype, api) ?? Object.getOwnPropertyDescriptor(Element.prototype, api); if (d?.get) Object.defineProperty(Element.prototype, api, { configurable: true, get() { note(api, this); return d.get.call(this); } }); }
  const gcs = window.getComputedStyle; window.getComputedStyle = function (el, ...a) { note("getComputedStyle", el); return gcs.call(this, el, ...a); };
  const cv = Element.prototype.checkVisibility; Element.prototype.checkVisibility = function (...a) { note("checkVisibility", this); return cv.apply(this, a); };
});
await s.goto();
await sleep(3000);
console.log([...(await s.page.evaluate(() => [...window.__who.entries()]))].sort((a, b) => b[1] - a[1]).slice(0, 14).map(([k, n]) => n + "x " + k).join("\n"));
await s.browser.close();

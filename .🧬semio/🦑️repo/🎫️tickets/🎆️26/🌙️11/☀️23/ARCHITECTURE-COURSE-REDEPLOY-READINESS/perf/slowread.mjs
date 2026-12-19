/** 🐢️ Hooks the layout readers and logs the DOM at the moment one blocks for more than 60 ms. Usage: node slowread.mjs <profile> <origin> */
import { open, sleep } from "./lib.mjs";
const [profile, origin] = process.argv.slice(2);
const s = await open(profile, { origin, cpu: Number(process.env.PERF_CPU ?? 4) });
await s.context.addInitScript(`(() => { window.__slow = [];
  const text = () => { const w = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT); let n = 0; while (w.nextNode()) if (w.currentNode.textContent.trim()) n++; return n; };
  const wrap = (proto, name, getter) => { const d = Object.getOwnPropertyDescriptor(proto, name); if (!d) return; const f = getter ? d.get : d.value; const g = function (...a) { const t = performance.now(); const r = f.apply(this, a); const dt = performance.now() - t; if (dt > 60) window.__slow.push({ name, dt: Math.round(dt), at: Math.round(t), texts: text(), app: !!document.querySelector('.course-app'), main: !!document.querySelector('main'), view: !!document.getElementById('semio-first-view'), stack: new Error().stack.split('\\n').slice(2, 5).join(' | ').slice(0, 300) }); return r; }; Object.defineProperty(proto, name, getter ? { ...d, get: g } : { ...d, value: g }); };
  wrap(Element.prototype, 'getBoundingClientRect'); wrap(Window.prototype, 'getComputedStyle'); wrap(HTMLElement.prototype, 'offsetHeight', true); wrap(HTMLElement.prototype, 'offsetWidth', true); wrap(Element.prototype, 'scrollHeight', true); wrap(Element.prototype, 'clientHeight', true); wrap(Element.prototype, 'scrollWidth', true); wrap(HTMLElement.prototype, 'offsetTop', true); wrap(Element.prototype, 'getClientRects'); })();`);
await s.goto(); if (process.env.PERF_CSS) await s.page.waitForSelector('html').then(() => s.page.addStyleTag({ content: process.env.PERF_CSS })); await sleep(7000);
console.log(JSON.stringify(await s.page.evaluate(() => ({ mainDisplay: getComputedStyle(document.querySelector('main')).display, slow: window.__slow.map((x) => [x.name, x.dt, x.texts]) }))));
await s.browser.close();

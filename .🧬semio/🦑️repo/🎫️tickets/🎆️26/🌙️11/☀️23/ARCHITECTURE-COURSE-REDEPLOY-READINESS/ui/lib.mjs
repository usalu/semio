/** 🎨️ Shared helpers of the UI probes: launches headless Chromium with a device class and gathers layout defects of the current page. */
import { createRequire } from "node:module";
import { mkdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";
const here = dirname(fileURLToPath(import.meta.url));
export const root = join(here, "../../../../../../../..");
export const out = join(here, "../🗑️generated/ui");
mkdirSync(out, { recursive: true });
process.env.PLAYWRIGHT_BROWSERS_PATH ??= join(root, ".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const require = createRequire(join(root, "node_modules") + "/");
export const { chromium } = require("playwright-core");
export const BASE = process.env.BASE ?? "http://127.0.0.1:6061/";
export const MOBILE_UA = "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Mobile Safari/537.36";
export const VIEWPORTS = [
  ["320x568", 320, 568, "phone"], ["375x667", 375, 667, "phone"], ["390x844", 390, 844, "phone"], ["412x915", 412, 915, "phone"],
  ["768x1024", 768, 1024, "tablet"], ["1024x768", 1024, 768, "tablet"], ["820x1180", 820, 1180, "tablet"],
  ["1280x800", 1280, 800, "desktop"], ["1440x900", 1440, 900, "desktop"], ["1920x1080", 1920, 1080, "desktop"], ["2560x1440", 2560, 1440, "desktop"],
];
export async function open(browser, [name, width, height, cls], opts = {}) {
  const touch = cls !== "desktop";
  const context = await browser.newContext({ viewport: { width, height }, hasTouch: touch, isMobile: cls === "phone", userAgent: cls === "phone" ? MOBILE_UA : undefined, locale: opts.locale ?? "de-DE", colorScheme: opts.scheme ?? "light", reducedMotion: opts.reducedMotion ?? "no-preference", forcedColors: opts.forcedColors ?? "none", deviceScaleFactor: opts.dpr ?? 1 });
  const page = await context.newPage();
  const logs = [];
  page.on("console", m => { if (["error", "warning"].includes(m.type())) logs.push(`${m.type()}: ${m.text().slice(0, 300)}`); });
  page.on("pageerror", e => logs.push(`pageerror: ${String(e).slice(0, 300)}`));
  return { context, page, logs, touch };
}
export const audit = () => {
  const issues = [];
  const vw = document.documentElement.clientWidth, vh = innerHeight;
  const sw = document.documentElement.scrollWidth;
  if (sw > vw + 1) issues.push(`h-overflow document ${sw} > ${vw}`);
  const name = e => (e.getAttribute("data-slot") || e.getAttribute("data-card") || e.tagName.toLowerCase()) + (e.getAttribute("aria-label") ? `[${e.getAttribute("aria-label").slice(0, 30)}]` : "") + ((e.textContent || "").trim().slice(0, 24) ? `"${(e.textContent || "").trim().slice(0, 24)}"` : "");
  const visible = e => { const s = getComputedStyle(e); const r = e.getBoundingClientRect(); return s.visibility !== "hidden" && s.display !== "none" && +s.opacity > 0 && r.width > 1.5 && r.height > 1.5 && !e.closest("[inert]"); };
  const inScroll = e => { for (let p = e.parentElement; p; p = p.parentElement) { const s = getComputedStyle(p); if (/(auto|scroll|hidden|clip)/.test(s.overflowX) && p.scrollWidth > p.clientWidth + 1 && p !== document.documentElement) return true; } return false; };
  const fixedBands = [...document.querySelectorAll("*")].filter(e => { const s = getComputedStyle(e); return s.position === "fixed" && visible(e) && e.getBoundingClientRect().width > vw * 0.5 && e.getBoundingClientRect().height < vh * 0.4 && e.getBoundingClientRect().height > 20; });
  const interactive = [...document.querySelectorAll('a[href],button,input:not([type=hidden]),select,textarea,[role=button],[role=tab],[role=radio],[role=checkbox],[role=switch],[role=menuitem],[tabindex]:not([tabindex="-1"])')].filter(visible);
  const touch = matchMedia("(pointer: coarse)").matches;
  for (const e of interactive) {
    const r = e.getBoundingClientRect();
    if (r.right > vw + 1 || r.left < -1) { if (!inScroll(e)) issues.push(`offscreen-x ${name(e)} ${Math.round(r.left)}..${Math.round(r.right)}`); }
    if (touch && (r.width < 43.5 || r.height < 43.5) && !e.closest("[data-pet],[aria-hidden=true],.course-card-link") && r.right > 0 && r.left < vw && r.bottom > 0 && r.top < vh && !(e.tagName === "INPUT" && e.type === "radio")) { const label = e.closest("label"); const lr = label?.getBoundingClientRect(); if (!(lr && lr.width >= 43.5 && lr.height >= 43.5)) issues.push(`target<44 ${name(e)} ${Math.round(r.width)}x${Math.round(r.height)}`); }
    const hasName = (e.getAttribute("aria-label") || e.getAttribute("aria-labelledby") || e.getAttribute("title") || (e.textContent || "").trim() || e.labels?.length || e.getAttribute("alt") || e.querySelector("img[alt]:not([alt=''])"));
    if (!hasName) issues.push(`unlabelled ${e.outerHTML.slice(0, 120)}`);
    for (const b of fixedBands) { if (b.contains(e)) continue; const q = b.getBoundingClientRect(); if (r.bottom > q.top + 2 && r.top < q.bottom - 2 && r.right > q.left && r.left < q.right && r.top >= 0 && r.top < vh) { const top = document.elementFromPoint(Math.min(vw - 1, Math.max(0, r.left + r.width / 2)), Math.min(vh - 1, Math.max(0, r.top + r.height / 2))); if (top && !e.contains(top) && !top.contains(e) && b.contains(top)) issues.push(`under-band ${name(e)} by ${name(b)}`); } }
  }
  const textEls = [...document.querySelectorAll("body *")].filter(e => visible(e) && [...e.childNodes].some(n => n.nodeType === 3 && n.textContent.trim()));
  for (const e of textEls) {
    const s = getComputedStyle(e);
    if (e.closest("[data-pet],svg,canvas")) continue;
    if ((s.overflowX === "hidden" || s.overflowX === "clip") && e.scrollWidth > e.clientWidth + 2 && s.textOverflow !== "ellipsis" && !inScroll(e)) issues.push(`clipped-x ${name(e)} ${e.scrollWidth}>${e.clientWidth}`);
    if (s.textOverflow === "ellipsis" && e.scrollWidth > e.clientWidth + 1 && !e.getAttribute("title") && !e.closest("[title]") && !e.getAttribute("aria-label")) issues.push(`truncated-no-title ${name(e)}`);
    if ((s.overflowY === "hidden" || s.overflowY === "clip") && e.scrollHeight > e.clientHeight + 2 && s.display !== "inline") issues.push(`clipped-y ${name(e)} ${e.scrollHeight}>${e.clientHeight}`);
    const fs = parseFloat(s.fontSize); if (fs < 11) issues.push(`tiny-text ${name(e)} ${fs}px`);
    const r = e.getBoundingClientRect();
    if (r.right > vw + 1 && !inScroll(e)) issues.push(`text-offscreen-x ${name(e)} right ${Math.round(r.right)}`);
  }
  const lum = c => { const [r, g, b] = c.map(v => { v /= 255; return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
  const parse = c => { const m = c.match(/rgba?\(([^)]+)\)/) ?? c.match(/color\(srgb ([^)]+)\)/); if (!m) return null; const p = m[1].split(/[ ,\/]+/).filter(Boolean).map(Number); if (c.startsWith("color(")) return [p[0] * 255, p[1] * 255, p[2] * 255, p[3] ?? 1]; return [p[0], p[1], p[2], p[3] ?? 1]; };
  const bg = e => { let a = [0, 0, 0, 0]; const layers = []; for (let p = e; p; p = p.parentElement) { const c = parse(getComputedStyle(p).backgroundColor); if (c && c[3] > 0) { layers.push(c); if (c[3] >= 1) break; } } let base = [255, 255, 255]; if (!layers.length || layers[layers.length - 1][3] < 1) base = matchMedia("(prefers-color-scheme: dark)").matches ? [16, 16, 16] : [255, 255, 255]; for (const c of layers.reverse()) base = base.map((v, i) => v * (1 - c[3]) + c[i] * c[3]); return base; };
  const low = new Map();
  for (const e of textEls) {
    if (e.closest("svg,canvas,[data-pet]")) continue;
    const s = getComputedStyle(e); if (s.backgroundImage !== "none" || +s.opacity < 1) continue;
    const fg = parse(s.color); if (!fg) continue;
    const b = bg(e); const f = fg.slice(0, 3).map((v, i) => v * fg[3] + b[i] * (1 - fg[3]));
    const l1 = lum(f), l2 = lum(b); const cr = (Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05);
    const fs = parseFloat(s.fontSize), bold = +s.fontWeight >= 700; const need = fs >= 24 || (fs >= 18.66 && bold) ? 3 : 4.5;
    if (cr < need && e.closest(":disabled,[aria-disabled=true],[data-disabled]") == null) low.set(name(e), cr.toFixed(2));
  }
  for (const [k, v] of [...low].slice(0, 12)) issues.push(`contrast ${v} ${k}`);
  const runs = [];
  for (const e of textEls) {
    if (e.closest("svg,canvas,[data-pet],[data-pets-layer],[aria-hidden=true],.sr-only,[data-slot=navbar],[data-slot=footer],header,footer,table,[data-slot=table],thead")) continue;
    for (const n of e.childNodes) {
      if (n.nodeType !== 3 || !n.textContent.trim()) continue;
      const range = document.createRange(); range.selectNodeContents(n);
      for (const r of range.getClientRects()) if (r.width > 2 && r.height > 4 && r.right > 0 && r.left < vw && r.bottom > 0 && r.top < vh) runs.push({ e, r, t: n.textContent.trim().slice(0, 20) });
    }
  }
  const seenPairs = new Set();
  for (let i = 0; i < runs.length; i++) for (let j = i + 1; j < runs.length; j++) {
    const a = runs[i], b = runs[j];
    if (a.e === b.e || a.e.contains(b.e) || b.e.contains(a.e)) continue;
    const w = Math.min(a.r.right, b.r.right) - Math.max(a.r.left, b.r.left), h = Math.min(a.r.bottom, b.r.bottom) - Math.max(a.r.top, b.r.top);
    if (w <= 2 || h <= 3) continue;
    if (w * h < 0.25 * Math.min(a.r.width * a.r.height, b.r.width * b.r.height)) continue;
    const key = a.t + "|" + b.t; if (seenPairs.has(key)) continue; seenPairs.add(key);
    issues.push(`text-overlap "${a.t}" x "${b.t}" ${Math.round(w)}x${Math.round(h)}`);
  }
  const lang = document.documentElement.lang;
  return { issues, lang, title: document.title };
};
export const launch = () => chromium.launch({ channel: "chromium" });

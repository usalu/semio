/** 📐️ The browser side of the Semio idiom acceptance test, one self-contained function (it is serialised into the page): computed radii and shadows, the seams between the cells of every shared-border owner, target sizes, regions that scroll outside a `Scrollable`, the page's own scrollbars, compositor overlays and text contrast. Thresholds and selectors come from `🧬️idiom.cases.json` (`geometry`); the cells and judged text elements are tagged `data-idiom-probe` and `data-idiom-contrast` for the third-party twins (Playwright `boundingBox`, axe-core).
 *
 * @see ./🧬️idiom.cases.json
 * @see ./🏃️run.mjs
 */

/** @param {import("./🧬️idiom.cases.json").default["geometry"]} cfg */
export const audit = (cfg) => {
  const { tolerance: tol } = cfg;
  const exempt = (e) => e.closest(cfg.exempt);
  const visible = (e) => { const s = getComputedStyle(e), r = e.getBoundingClientRect(); return s.display !== "none" && s.visibility !== "hidden" && r.width > 0 && r.height > 0; };
  const name = (e) => (e.getAttribute("data-slot") || e.className?.toString().split(" ")[0] || e.tagName.toLowerCase()).slice(0, 40);
  const out = { radius: [], shadow: [], gap: [], target: [], scroll: [], overlay: [], contrast: [] };
  const coarse = matchMedia("(pointer: coarse)").matches;
  const all = [...document.body.querySelectorAll("*")].filter((e) => !exempt(e) && visible(e));
  for (const e of all) {
    const s = getComputedStyle(e);
    const radii = [s.borderTopLeftRadius, s.borderTopRightRadius, s.borderBottomLeftRadius, s.borderBottomRightRadius];
    if (radii.some((v) => parseFloat(v) > tol.radius)) out.radius.push(`${name(e)} ${radii[0]}`);
    if (s.boxShadow !== "none" && s.boxShadow.split(/,(?![^(]*\))/).some((layer) => !/rgba\([^)]*,\s*0\)/.test(layer) || layer.trim() === "")) out.shadow.push(`${name(e)} ${s.boxShadow.slice(0, 40)}`);
  }
  const cells = [];
  let probe = 0;
  for (const o of [...document.querySelectorAll(cfg.owners)].filter(visible)) {
    const s = getComputedStyle(o);
    const kids = [...o.children].filter((c) => c.matches(cfg.cells) && visible(c));
    if (kids.length < 2) continue;
    if (parseFloat(s.rowGap) > tol.margin || parseFloat(s.columnGap) > tol.margin) out.gap.push(`gap ${s.rowGap}/${s.columnGap} on ${name(o)}`);
    for (const c of kids) {
      const m = getComputedStyle(c);
      if ([m.marginTop, m.marginRight, m.marginBottom, m.marginLeft].some((v) => parseFloat(v) > tol.margin)) out.gap.push(`margin on ${name(c)}`);
      c.setAttribute(cfg.scroll.tag, String(probe));
      const r = c.getBoundingClientRect();
      cells.push({ i: probe, x: r.x, y: r.y, w: r.width, h: r.height });
      probe += 1;
    }
    const rects = kids.map((c) => c.getBoundingClientRect());
    rects.forEach((a, i) => {
      let best = 1e9, bestV = 1e9;
      rects.forEach((b, j) => {
        if (i === j) return;
        if (Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top) > 1) { const d = b.left - a.right; if (d > -1 && d < best) best = d; }
        if (Math.min(a.right, b.right) - Math.max(a.left, b.left) > 1) { const d = b.top - a.bottom; if (d > -1 && d < bestV) bestV = d; }
      });
      if (best < 1e9 && best > tol.seam) out.gap.push(`horizontal gap ${best.toFixed(1)}px in ${name(o)}`);
      if (bestV < 1e9 && bestV > tol.seam) out.gap.push(`vertical gap ${bestV.toFixed(1)}px in ${name(o)}`);
    });
  }
  const min = coarse ? cfg.targets.coarse : cfg.targets.fine;
  for (const e of [...document.querySelectorAll(cfg.interactive)].filter((x) => !exempt(x) && visible(x))) {
    if (e.closest("[aria-hidden=true],[inert]") || e.disabled || getComputedStyle(e).display === "inline") continue;
    let r = e.getBoundingClientRect();
    if (r.width <= 2 || r.height <= 2) continue;
    if (e.tagName === "INPUT" && /^(radio|checkbox)$/.test(e.type)) { const label = e.closest("label") ?? e.labels?.[0]; if (label) r = label.getBoundingClientRect(); }
    if ((coarse && (r.width < min - tol.margin || r.height < min - tol.margin)) || (!coarse && r.height < min - tol.margin)) out.target.push(`${name(e)} ${Math.round(r.width)}x${Math.round(r.height)} < ${min}`);
  }
  for (const e of all) {
    const s = getComputedStyle(e);
    if (e === document.documentElement || e === document.body || /^(INPUT|TEXTAREA|SELECT)$/.test(e.tagName)) continue;
    const scrolls = /(auto|scroll)/.test(s.overflowX) && e.scrollWidth > e.clientWidth + 1 || /(auto|scroll)/.test(s.overflowY) && e.scrollHeight > e.clientHeight + 1;
    if (scrolls && !e.closest(cfg.scroll.area)) out.scroll.push(`overflow outside scroll-area: ${name(e)} ${e.scrollWidth}x${e.scrollHeight} in ${e.clientWidth}x${e.clientHeight}`);
  }
  const page = document.scrollingElement;
  if (innerWidth >= cfg.scroll.pageScrollFreeFromWidth && (page.scrollHeight > innerHeight + 1 || page.scrollWidth > innerWidth + 1)) out.scroll.push(`page scrolls ${page.scrollWidth}x${page.scrollHeight} in ${innerWidth}x${innerHeight}`);
  for (const f of [...document.querySelectorAll("[data-shared-border-frame]:not([data-shared-border-passive])")].filter((x) => !exempt(x) && visible(x) && x.getBoundingClientRect().width > 4)) {
    const n = f.querySelectorAll(":scope > svg[data-shared-border-overlay]").length;
    if (n > 1) out.overlay.push(`${n} overlays on ${name(f)}`);
  }
  const lum = (c) => { const [r, g, b] = c.map((v) => { v /= 255; return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
  const parse = (c) => { const m = c.match(/rgba?\(([^)]+)\)/) ?? c.match(/color\(srgb ([^)]+)\)/); if (!m) return null; const p = m[1].split(/[ ,/]+/).filter(Boolean).map(Number); return c.startsWith("color(") ? [p[0] * 255, p[1] * 255, p[2] * 255, p[3] ?? 1] : [p[0], p[1], p[2], p[3] ?? 1]; };
  const dark = matchMedia("(prefers-color-scheme: dark)").matches;
  const backdrop = (e) => { const layers = []; for (let p = e; p; p = p.parentElement) { const c = parse(getComputedStyle(p).backgroundColor); if (c && c[3] > 0) { layers.push(c); if (c[3] >= 1) break; } } let base = layers.length && layers[layers.length - 1][3] >= 1 ? [0, 0, 0] : dark ? [16, 16, 16] : [255, 255, 255]; for (const c of layers.reverse()) base = base.map((v, i) => v * (1 - c[3]) + c[i] * c[3]); return base; };
  const judged = [];
  for (const e of all.filter((x) => [...x.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim()))) {
    const s = getComputedStyle(e);
    if (s.backgroundImage !== "none" || +s.opacity < 1 || e.closest(":disabled,[aria-disabled=true],[data-disabled]")) continue;
    const fg = parse(s.color);
    if (!fg) continue;
    const b = backdrop(e), f = fg.slice(0, 3).map((v, i) => v * fg[3] + b[i] * (1 - fg[3]));
    const l1 = lum(f), l2 = lum(b), ratio = (Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05);
    const size = parseFloat(s.fontSize), large = size >= tol.largeTextPx || (size >= tol.largeBoldTextPx && +s.fontWeight >= 700);
    const ok = ratio >= (large ? tol.contrastLarge : tol.contrastNormal);
    e.setAttribute("data-idiom-contrast", ok ? "pass" : "fail");
    judged.push(ok);
    if (!ok) out.contrast.push(`${ratio.toFixed(2)} ${name(e)}`);
  }
  const counts = Object.fromEntries(Object.entries(out).flatMap(([k, v]) => [[k, [...new Set(v)].slice(0, 8)], [`${k}Count`, v.length]]));
  return { ...counts, cells, touch: coarse, judged: judged.length };
};

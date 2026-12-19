/** 📐️ The browser side of the Semio idiom acceptance test, one self-contained function (it is serialised into the page): computed radii and shadows, the seams between the cells of every shared-border owner, target sizes, regions that scroll outside a `Scrollable`, the page's own scrollbars, compositor overlays and text contrast. Thresholds and selectors come from `🧬️idiom.cases.json` (`geometry`); the cells and judged text elements are tagged `data-idiom-probe` and `data-idiom-contrast` for the third-party twins (Playwright `boundingBox`, axe-core).
 *
 * @see ./🧬️idiom.cases.json
 * @see ./🏃️run.mjs
 */

/** @param {import("./🧬️idiom.cases.json").default["geometry"]} cfg */
export const audit = (cfg) => {
  const { tolerance: tol } = cfg;
  const exempt = (e) => e.closest(cfg.exempt);
  const layered = (e) => { for (let a = e; a && a !== document.body; a = a.parentElement) if (/^(sticky|fixed)$/.test(getComputedStyle(a).position)) return true; return false; };
  const kidsOf = (e) => [...e.children].flatMap((c) => getComputedStyle(c).display === "contents" ? kidsOf(c) : [c]);
  const visible = (e) => { const s = getComputedStyle(e); if (s.display === "contents") return kidsOf(e).some(visible); const r = e.getBoundingClientRect(); return s.display !== "none" && s.visibility !== "hidden" && r.width > 0 && r.height > 0; };
  const rectOf = (e) => {
    if (getComputedStyle(e).display !== "contents") return e.getBoundingClientRect();
    const rs = kidsOf(e).filter(visible).map(rectOf);
    if (!rs.length) return e.getBoundingClientRect();
    const left = Math.min(...rs.map((r) => r.left)), top = Math.min(...rs.map((r) => r.top)), right = Math.max(...rs.map((r) => r.right)), bottom = Math.max(...rs.map((r) => r.bottom));
    return new DOMRect(left, top, right - left, bottom - top);
  };
  const name = (e) => (e.getAttribute("data-slot") || e.className?.toString().split(" ")[0] || e.tagName.toLowerCase()).slice(0, 40);
  const label = (e) => `${name(e)}${[...e.classList].filter((c) => c.startsWith("course-")).slice(0, 2).map((c) => `.${c}`).join("")}`;
  const out = { radius: [], shadow: [], gap: [], inset: [], frame: [], track: [], target: [], scroll: [], overlay: [], contrast: [], float: [], double: [] };
  const coarse = matchMedia("(pointer: coarse)").matches;
  const all = [...document.body.querySelectorAll("*")].filter((e) => !exempt(e) && visible(e));
  for (const e of all) {
    const s = getComputedStyle(e);
    const radii = [s.borderTopLeftRadius, s.borderTopRightRadius, s.borderBottomLeftRadius, s.borderBottomRightRadius];
    if (radii.some((v) => parseFloat(v) > tol.radius)) out.radius.push(`${name(e)} ${radii[0]}`);
    if (s.boxShadow !== "none" && s.boxShadow.split(/,(?![^(]*\))/).some((layer) => !/rgba\([^)]*,\s*0\)/.test(layer) || layer.trim() === "")) out.shadow.push(`${name(e)} ${s.boxShadow.slice(0, 40)}`);
  }
  document.querySelectorAll(`[${cfg.scroll.tag}]`).forEach((e) => e.removeAttribute(cfg.scroll.tag));
  const cells = [];
  let probe = 0;
  for (const o of [...document.querySelectorAll(cfg.owners)].filter(visible)) {
    const s = getComputedStyle(o);
    const kids = kidsOf(o).filter((c) => c.matches(cfg.cells) && visible(c));
    if (kids.length < 2) continue;
    if (parseFloat(s.rowGap) > tol.margin || parseFloat(s.columnGap) > tol.margin) out.gap.push(`gap ${s.rowGap}/${s.columnGap} on ${name(o)}`);
    for (const c of kids) {
      const m = getComputedStyle(c);
      if ([m.marginTop, m.marginRight, m.marginBottom, m.marginLeft].some((v) => parseFloat(v) > tol.margin)) out.gap.push(`margin on ${name(c)}`);
      c.setAttribute(cfg.scroll.tag, String(probe));
      const r = rectOf(c);
      cells.push({ i: probe, x: r.x, y: r.y, w: r.width, h: r.height });
      probe += 1;
    }
    const rects = kids.map(rectOf);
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
    const cols = s.display === "grid" ? s.gridTemplateColumns.split(" ").map(parseFloat).filter((v) => !Number.isNaN(v)) : [];
    if (cols.length) {
      const ro = rectOf(o), origin = ro.left + parseFloat(s.paddingLeft) + parseFloat(s.borderLeftWidth), pitch = parseFloat(s.columnGap) || 0;
      rects.forEach((r, i) => {
        const from = cols.findIndex((_, k) => Math.abs(cols.slice(0, k).reduce((sum, v) => sum + v + pitch, 0) - (r.left - origin)) <= tol.seam);
        const fits = from >= 0 && cols.slice(from).some((_, n) => Math.abs(cols.slice(from, from + n + 1).reduce((sum, v) => sum + v, 0) + pitch * n - r.width) <= tol.seam);
        if (!fits) out.track.push(`cell ${Math.round(r.width)}px wide at ${Math.round(r.left - origin)} fits no run of the columns ${cols.map(Math.round).join("/")} in ${label(o)}`);
      });
    } else if (s.display === "flex" && s.flexWrap !== "nowrap" && s.flexDirection.startsWith("row")) {
      const left = new Map();
      rects.forEach((r) => { const key = Math.round(r.left / (tol.seam * 2)); left.set(key, [...(left.get(key) ?? []), r]); });
      const inner = rectOf(o).width - parseFloat(s.paddingLeft) - parseFloat(s.paddingRight);
      for (const same0 of left.values()) {
        const same = same0.filter((r) => Math.abs(r.width - inner) > tol.seam);
        const lines = new Set(same.map((r) => Math.round(r.top)));
        const widths = same.map((r) => r.width);
        if (lines.size > 1 && Math.max(...widths) - Math.min(...widths) > tol.seam) out.track.push(`cells of one column are ${widths.map(Math.round).join("/")}px wide in ${label(o)}`);
      }
    }
  }
  const pad = (() => { const probe = document.createElement("div"); probe.style.cssText = "position:absolute;visibility:hidden;padding-left:var(--course-pad,0px)"; (document.querySelector(".course-app") ?? document.body).append(probe); const v = parseFloat(getComputedStyle(probe).paddingLeft); probe.remove(); return v; })();
  if (pad > 0) {
    const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    for (let n = walker.nextNode(); n; n = walker.nextNode()) {
      const host = n.parentElement;
      if (!n.textContent.trim() || !host || exempt(host) || !visible(host) || host.closest(".sr-only,[aria-hidden=true],[inert],script,style")) continue;
      const range = document.createRange();
      range.selectNodeContents(n);
      let t = range.getBoundingClientRect();
      const cell = host.closest(cfg.cells);
      let hidden = false;
      for (let a = host; a && a !== cell; a = a.parentElement) {
        const r = a.getBoundingClientRect(), o = getComputedStyle(a);
        if (r.width <= 2 || r.height <= 2) hidden = true;
        if (/^(auto|scroll)$/.test(o.overflowX) && a.scrollWidth > a.clientWidth + 1 && (t.right > r.right + 0.5 || t.left < r.left - 0.5)) hidden = true;
        if (/^(hidden|clip)$/.test(o.overflowX) || /^(hidden|clip)$/.test(o.overflowY)) t = new DOMRect(Math.max(t.left, r.left), Math.max(t.top, r.top), Math.max(0, Math.min(t.right, r.right) - Math.max(t.left, r.left)), Math.max(0, Math.min(t.bottom, r.bottom) - Math.max(t.top, r.top)));
      }
      if (hidden) continue;
      if (t.width <= 2 || t.height <= 2 || !cell || !visible(cell) || cell.matches(cfg.scroll.area)) continue;
      const c = rectOf(cell);
      const sides = { left: t.left - c.left, right: c.right - t.right, top: t.top - c.top, bottom: c.bottom - t.bottom };
      const need = { left: pad * cfg.inset.inline, right: pad * cfg.inset.inline, top: pad * cfg.inset.block, bottom: pad * cfg.inset.block };
      if (Object.values(sides).some((v) => v < -tol.seam)) continue;
      for (const side of Object.keys(sides)) if (sides[side] < need[side] - cfg.inset.slack) out.inset.push(`${sides[side].toFixed(1)}px < ${need[side].toFixed(1)} ${side} of "${n.textContent.trim().slice(0, 24)}" in ${label(cell)} > ${host.tagName.toLowerCase()}${label(host).slice(name(host).length)}`);
    }
    for (const b of all.filter((e) => e.matches(cfg.cells))) {
      const p = b.parentElement?.closest(cfg.cells);
      if (!p || !visible(p)) continue;
      const rb = rectOf(b), rp = rectOf(p);
      if (rb.width <= 0 || rp.width <= 0) continue;
      const gaps = [rb.left - rp.left, rp.right - rb.right, rb.top - rp.top, rp.bottom - rb.bottom];
      const others = [...p.querySelectorAll(cfg.cells)].filter((o) => o !== b && !b.contains(o) && !o.contains(b) && visible(o)).map(rectOf);
      const strips = [new DOMRect(rp.left, rb.top, gaps[0], rb.height), new DOMRect(rb.right, rb.top, gaps[1], rb.height), new DOMRect(rb.left, rp.top, rb.width, gaps[2]), new DOMRect(rb.left, rb.bottom, rb.width, gaps[3])];
      const empty = (strip) => !others.some((o) => Math.min(o.right, strip.right) - Math.max(o.left, strip.left) > 1 && Math.min(o.bottom, strip.bottom) - Math.max(o.top, strip.top) > 1);
      const floating = (v, i) => v > tol.seam && v <= pad * cfg.inset.frame && empty(strips[i]);
      if ((floating(gaps[0], 0) && floating(gaps[1], 1)) || (floating(gaps[2], 2) && floating(gaps[3], 3))) out.frame.push(`${name(b)} sits ${gaps.map((v) => Math.round(v)).join("/")}px inside ${label(p)}`);
    }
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
  const seams = (() => {
    const clear = (c) => { const m = parse(c); return !m || m[3] < 0.02; };
    const edge = (s) => ["Top", "Right", "Bottom", "Left"].some((side) => parseFloat(s[`border${side}Width`]) >= 0.5 && s[`border${side}Style`] !== "none" && !clear(s[`border${side}Color`]));
    const ground = (e) => { for (let p = e.parentElement; p; p = p.parentElement) { const c = getComputedStyle(p).backgroundColor; if (!clear(c)) return c; } return ""; };
    const hairline = (e) => [...e.querySelectorAll("svg[data-slot='window-chrome-frame-border'],svg[data-shared-border-overlay]")].some((v) => v.parentElement === e || v.parentElement.parentElement === e);
    const found = new Map();
    for (const e of all) {
      const s = getComputedStyle(e);
      if (s.display === "contents" || e.closest(`.sr-only,[data-shared-border-passive],${cfg.seams.skip}`)) continue;
      const r = e.getBoundingClientRect();
      if (r.width <= 4 || r.height <= 4) continue;
      let clipped = false;
      for (let a = e.parentElement; a && a !== document.body; a = a.parentElement) { const q = a.getBoundingClientRect(), o = getComputedStyle(a); if ((q.width <= 2 || q.height <= 2) && /(hidden|clip)/.test(o.overflowX + o.overflowY)) { clipped = true; break; } }
      if (clipped) continue;
      const line = e.matches("[data-shared-border-frame]") || edge(s);
      const fill = e.matches(cfg.seams.structural) && !clear(s.backgroundColor) && s.backgroundColor !== ground(e);
      if (line || fill || e.matches(cfg.cells) || e.matches(cfg.seams.cells)) found.set(e, { line, o: !!e.closest(cfg.seams.floating) || layered(e), s: !!e.parentElement?.closest(cfg.scroll.area), bw: [s.borderTopWidth, s.borderRightWidth, s.borderBottomWidth, s.borderLeftWidth].map((v) => parseFloat(v) || (hairline(e) ? 1 : 0)) });
    }
    const index = new Map();
    for (const e of found.keys()) {
      let i = e.getAttribute(cfg.scroll.tag);
      if (i === null) { i = String(probe); probe += 1; e.setAttribute(cfg.scroll.tag, i); const r = e.getBoundingClientRect(); cells.push({ i: +i, x: r.x, y: r.y, w: r.width, h: r.height }); }
      index.set(e, +i);
    }
    const boxes = [...found].map(([e, { line, bw, s, o }]) => { let p = e.parentElement; while (p && !found.has(p)) p = p.parentElement; const r = e.getBoundingClientRect(); return { i: index.get(e), p: p ? index.get(p) : -1, x: r.x, y: r.y, w: r.width, h: r.height, line, bw, s, o, n: label(e) }; });
    return { ...new Function(`return ${cfg.judge}`)()(boxes, pad, cfg.seams.flush, cfg.seams.double, tol.seam), boxes, pad };
  })();
  out.float.push(...seams.float);
  out.double.push(...seams.double);
  const counts = Object.fromEntries(Object.entries(out).flatMap(([k, v]) => [[k, [...new Set(v)].slice(0, 8)], [`${k}Count`, v.length]]));
  return { ...counts, cells, drawn: seams.boxes, pad, touch: coarse, judged: judged.length };
};

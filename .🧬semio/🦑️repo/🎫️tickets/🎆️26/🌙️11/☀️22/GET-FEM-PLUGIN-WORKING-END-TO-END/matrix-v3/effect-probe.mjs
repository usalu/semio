/** ⏱️ Effect probe of the v3 matrix: one in-page primitive that times the first visible effect of ONE input with the page's own clock, so the number is the app's and never the harness's (Playwright round trips, predicate polling, screenshot hashing).
 * Use: `await page.evaluate(([spec, o]) => window.__fx.arm(spec, o), [spec, { from }])`, perform the input, `await page.evaluate(ms => window.__fx.wait(ms), 15000)` returns `{ fired, ms, matchMs, downMs }` where `ms` is the first matching paint (the animation frame after the DOM mutation or draw that satisfied the spec) minus the input event timestamp.
 * Every spec is compared with the page state at the first input after arming, so changes before the input never count. Spec (declarative, serialisable; keys are ANDed, `any` is an OR of specs): `pressed`/`unpressed` button name or `{ sel }`; `text`/`gone` regex source tested on the visible page text; `exists` css (visible); `treeText` regex on any tree; `metric` `{ name: groupCount|count|summarySum|selN, arg, op: eq|gt|gte|lt|lte, n: number | "base" | { base: delta } }`; `sel` `{ op: picked|summary|eq|gt|gte|lt|lte, n }` on the Inspection selection; `changed` css whose joined text over all matches differs from its text at the first input; `appears` regex source that matches the page text now and did not at the first input; `field` `{ sel, ne | eq }` input value or aria-valuenow; `checked` `{ name | sel, value }`; `newRow` `{ sel, re }` a visible element whose text matches `re` and was absent at the first input; metric `rows` with arg `{ sel, re }` counts visible elements whose text matches `re`; `drew` true once a large canvas was drawn after the input (needs `installCamProbe`).
 * Input timestamp: `from: "release"` (default: first pointerup, keydown, click, input, change or wheel), `"key"` (first keydown, for fill then Enter commits), `"down"` (first pointerdown, keydown, wheel, input, change), `"move"` (first pointermove), `"any"`. */
export function installEffectProbe() {
  if (window.__fx) return;
  const now = () => performance.now();
  const F = window.__fx = { gen: 0, armed: false, fired: false, done: false, ref: 0, down: 0, match: 0, paint: 0, base: {}, spec: null, from: "release", frames: false, drewAt: null };
  const stamp = e => (e.timeStamp > 0 && e.timeStamp <= now() + 5 ? e.timeStamp : now());
  const q = (s, root = document) => [...root.querySelectorAll(s)];
  const tx = e => (e?.textContent ?? "").replace(/\s+/g, " ").trim();
  const rowText = e => (e.innerText ?? e.textContent ?? "").replace(/\s+/g, " ").trim();
  const shown = e => !!e && (e.offsetParent !== null || e.getClientRects().length > 0) && e.getBoundingClientRect().height > 0;
  const inspection = () => { const all = document.querySelectorAll('[id="framework.panelTab.framework.panel.inspection"] [role=tree]'); return all.length ? all[all.length - 1] : null; };
  const sel = () => {
    const t = (inspection()?.innerText ?? "").replace(/[\r\n]+/g, " | "), many = /(\d+)\s+selected/i.exec(t), id = /\bID\s+(?:\|\s*)?(\S+)/.exec(t), summary = /Schema/i.test(t) && !many && !id;
    return { text: t, summary, n: many ? Number(many[1]) : id ? 1 : summary ? 0 : t.trim() ? 1 : 0 };
  };
  const named = (name, role) => q(role).find(e => (e.getAttribute("aria-label") ?? tx(e)) === name);
  const press = name => { const b = typeof name === "object" ? q(name.sel).pop() : q("button,[role=button]").find(e => (e.getAttribute("aria-label") ?? tx(e)) === name); return b ? { on: b.getAttribute("aria-pressed") === "true" || (b.getAttribute("aria-pressed") === null && b.getAttribute("aria-expanded") === "true") } : null; };
  const metric = (name, arg) => {
    if (name === "count") return q(arg).length;
    if (name === "rows") return q(arg.sel).filter(shown).filter(e => new RegExp(arg.re).test(rowText(e))).length;
    if (name === "selN") return sel().n;
    if (name === "groupCount") { const t = q("[role=tree] button,[role=tree] [role=button]").map(tx).find(s => new RegExp(`^${arg} \\((\\d+)\\)$`).test(s)); return t ? Number(/\((\d+)\)/.exec(t)[1]) : null; }
    if (name === "summarySum") { const t = sel().text; let n = 0, k = 0; for (const m of t.matchAll(/(Nodes|Elements|Solids|Regions|Supports|Load Cases|Combinations|Materials|Sections)\s+(?:\|\s*)?(\d+)/g)) { n += Number(m[2]); k++; } return k ? n : null; }
    return null;
  };
  const cmp = (v, op, n) => v !== null && v !== undefined && (op === "eq" ? v === n : op === "gt" ? v > n : op === "gte" ? v >= n : op === "lt" ? v < n : v <= n);
  const goal = (n, base) => (n === "base" ? base : n !== null && typeof n === "object" ? base + n.base : n);
  const val = el => (el ? (el.value ?? el.getAttribute("aria-valuenow") ?? tx(el)) : null);
  const seen = re => re.test(document.body.innerText ?? "");
  const drew = () => { const c = window.__cam; if (c && c.paint !== null && c.paint !== undefined) { F.drewAt = c.paint; return true; } return false; };
  const holds = (spec, base, rec) => {
    let all = true;
    for (const [k, a] of Object.entries(spec)) {
      let ok = true;
      if (k === "any") { const rs = a.map((s, i) => holds(s, (base[`any${i}`] ??= {}), rec)); ok = rs.some(Boolean); }
      else if (k === "pressed") ok = press(a)?.on === true;
      else if (k === "unpressed") ok = press(a)?.on === false;
      else if (k === "text") ok = seen(new RegExp(a));
      else if (k === "appears") { const has = seen(new RegExp(a)); if (rec) base[`a:${a}`] = has; else ok = has && !base[`a:${a}`]; }
      else if (k === "gone") ok = !seen(new RegExp(a));
      else if (k === "exists") ok = q(a).some(shown);
      else if (k === "treeText") ok = q("[role=tree]").some(e => new RegExp(a).test(e.textContent ?? ""));
      else if (k === "metric") { const key = `m:${a.name}:${a.arg}`, v = metric(a.name, a.arg); if (rec) base[key] = v; else ok = cmp(v, a.op, goal(a.n, base[key])); }
      else if (k === "sel") { const s = sel(); if (rec) base.sel = s; else ok = a.op === "picked" ? !s.summary && s.n >= 1 && s.text !== base.sel.text : a.op === "summary" ? s.summary : cmp(s.n, a.op, goal(a.n, base.sel.n)); }
      else if (k === "changed") { const t = q(a).map(tx).join("\u00a6"); if (rec) base[`c:${a}`] = t; else ok = t !== base[`c:${a}`]; }
      else if (k === "field") { const v = val(q(a.sel).pop()); ok = "ne" in a ? v !== null && v !== String(a.ne) : v === String(a.eq); }
      else if (k === "checked") { const e = a.sel ? q(a.sel).pop() : named(a.name, "[role=checkbox],[role=switch],[role=radio],input[type=checkbox],input[type=radio]"); ok = (e ? e.getAttribute("aria-checked") === "true" || e.checked === true : null) === a.value; }
      else if (k === "newRow") { const rows = new Set(q(a.sel).filter(shown).map(rowText)); if (rec) base.rows = rows; else ok = [...rows].some(t => new RegExp(a.re).test(t) && !base.rows.has(t)); }
      else if (k === "drew") ok = drew() === a;
      if (!ok) all = false;
    }
    return all;
  };
  const finish = () => { F.armed = false; F.done = true; F.onDone?.(); };
  const check = () => {
    if (!F.armed || F.fired || !F.ref || !holds(F.spec, F.base, false)) return;
    F.fired = true; const gen = F.gen; F.match = F.drewAt !== null && (F.spec.drew === true || F.spec.any) ? Math.min(now(), F.drewAt) : now();
    requestAnimationFrame(() => { if (F.paint || gen !== F.gen) return; const c = window.__cam; F.paint = c && c.frame && c.frame >= F.match && F.drewAt !== null ? c.frame : Math.max(F.match, now()); finish(); });
    setTimeout(() => { if (!F.paint && gen === F.gen) { F.paint = F.match; finish(); } }, 250);
  };
  new MutationObserver(check).observe(document, { subtree: true, childList: true, characterData: true, attributes: true });
  const CLASS = { key: ["keydown"], release: ["pointerup", "keydown", "click", "input", "change", "wheel"], down: ["pointerdown", "keydown", "wheel", "input", "change", "click"], move: ["pointermove"], any: ["pointerdown", "pointerup", "keydown", "click", "input", "change", "wheel", "pointermove"] };
  for (const type of new Set(Object.values(CLASS).flat())) window.addEventListener(type, e => {
    if (!F.armed) return;
    const t = stamp(e);
    if (!F.based && (type !== "pointermove" || F.from === "move" || F.from === "any")) { F.base = {}; holds(F.spec, F.base, true); F.based = true; }
    if (!F.down && CLASS.down.includes(type)) F.down = t;
    if (!F.ref && CLASS[F.from].includes(type)) { F.ref = t; setTimeout(check, 0); if (F.frames) requestAnimationFrame(loop); }
  }, true);
  const loop = () => { if (!F.armed || F.fired) return; check(); requestAnimationFrame(loop); };
  F.arm = (spec, o = {}) => {
    Object.assign(F, { gen: F.gen + 1, spec, from: o.from ?? "release", armed: true, fired: false, done: false, ref: 0, down: 0, match: 0, paint: 0, base: {}, based: false, drewAt: null, onDone: null });
    F.frames = JSON.stringify(spec).includes('"drew"');
    window.__cam?.arm?.();
    holds(spec, F.base, true);
    return true;
  };
  F.read = () => { const ok = F.fired && F.paint > 0 && F.ref > 0; return { fired: ok, done: F.done, ref: F.ref, down: F.down, match: F.match, paint: F.paint, ms: ok ? Math.max(0, Math.round(F.paint - F.ref)) : -1, matchMs: ok ? Math.max(0, Math.round(F.match - F.ref)) : -1, downMs: ok && F.down ? Math.max(0, Math.round(F.paint - F.down)) : -1 }; };
  F.wait = ms => new Promise(res => {
    const gen = F.gen, t = setTimeout(() => { if (gen !== F.gen) return res(F.read()); F.armed = false; F.done = true; res(F.read()); }, ms);
    F.onDone = () => { clearTimeout(t); res(F.read()); };
    if (F.done) F.onDone();
  });
  F.disarm = () => { F.armed = false; };
}

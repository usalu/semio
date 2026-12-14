/** 📈 Results checks of the v3 matrix: display source/mode, playback, analysis settings, re-solve behaviour, captions. */
import { mk } from "./checks-core.mjs";
import { same } from "./lib.mjs";

const SKIP = why => ({ pass: null, observed: `SKIP: ${why}` });

export function resultsChecks(a) {
  const d = a.dim, K = [];
  const add = (...args) => K.push(mk(...args));
  const RC = a.resultsClip;
  const ctl = async (x, label, key, transport) => {
    await x.panel("Results", true);
    for (const role of ["combobox", "spinbutton", "slider", "textbox"]) { const l = x.page.getByRole(role, { name: label, exact: true }).first(); if (await l.count()) return { loc: l, role, label }; }
    const sel = transport ? `[id$="-play-results.transport.${key}"]` : `[id$="-play-results.${key}.control"]`;
    const l = x.page.locator(sel).first();
    if (await l.count()) { const tag = await l.evaluate(e => e.tagName + ":" + (e.type ?? "") + ":" + (e.getAttribute("role") ?? "")); return { loc: l, role: /combobox/.test(tag) ? "combobox" : /range|slider/.test(tag) ? "slider" : /number/.test(tag) ? "spinbutton" : /INPUT/.test(tag) ? "textbox" : "button", label }; }
    return null;
  };
  const tbtn = async (x, name, key) => { await x.panel("Results", true); const b = x.page.getByRole("button", { name, exact: true }).first(); if (await b.count()) return b; const l = x.page.locator(`[id$="-play-results.transport.${key}"]`).first(); return (await l.count()) ? l : null; };
  const settleEdit = async (x, max = 200000) => { await x.until(async () => a.pending.test(await x.caption()), 12000, 40); return x.solved(max); };
  const playing = async x => { if (/▶/.test(await x.caption())) return true; if (d === 3) return false; const h = new Set([await x.hash(RC)]); for (let i = 0; i < 3; i++) { await x.page.waitForTimeout(700); h.add(await x.hash(RC)); } return h.size > 1; };
  const settlePlayback = async (x, want, max = 20000) => (await x.until(async () => (await playing(x)) === want, max, 400)) >= 0;
  const ensurePaused = async x => { const p = await tbtn(x, /^Play$/, "play"); if (!p) return false; if (await playing(x)) { await p.click(); await settlePlayback(x, false); } return !(await playing(x)); };
  const RESULT_FX = { any: [{ appears: a.pending.source }, { drew: true }] };
  const probed = async (x, spec, go) => { x.fxEdit = { spec, armed: false }; try { const out = await go(); const probe = x.fxEdit.armed ? await x.fxWait(8000) : { fired: false, ms: -1 }; return { out, probe, t: x.fxT0 }; } finally { x.fxEdit = null; await x.fxOff(); } };
  const firstEffect = async (x, c0, h0, p, step) => { const e = await x.until(async () => p.probe.fired || (await x.caption()) !== c0 || (await x.hash(RC)) !== h0, 45000, 40); if (e >= 0) x.record(p.probe, step, Date.now() - p.t); return e; };
  const docValue = async (x, label, want, ms = 20000) => { await x.toSummary(); const at = await x.until(async () => (await analysisValue(x, label)) === want, ms, 80); return { at, value: await analysisValue(x, label) }; };
  const analysisValue = async (x, label) => { const m = new RegExp(String.raw`${label}\s+(-?[\d.]+(?:e[-+]?\d+)?)`, "i").exec(await x.text()); return m ? Number(m[1]) : null; };
  const frames = async (x, n = 8, dt = 600) => { const hs = []; for (let i = 0; i < n; i++) { await x.page.waitForTimeout(dt); hs.push(await x.hash(RC)); } return hs; };
  const pickOpt = async (x, label, key, want) => {
    const c = await ctl(x, label, key); if (!c) return { ok: false, why: `control ${label} missing` };
    const p = await probed(x, RESULT_FX, () => x.chooseOption(c.loc, want instanceof RegExp || typeof want === "number" ? want : new RegExp(`^${want}`))), r = p.out; if (!r.ok) return { ok: false, why: `option ${want} not in [${r.options}]` };
    const t0 = Date.now() - r.ms;
    await x.until(async () => { const v = await x.readField(await ctl(x, label, key)); return want instanceof RegExp ? want.test(v) : same(v, r.picked); }, 20000, 40); const shown = await x.readField((await ctl(x, label, key)));
    return { ok: true, picked: r.picked, shown, options: r.options, t0, p: { probe: p.probe, t: t0 } };
  };
  const display = (id, label, key, optRe, inv, resultCaption, settleBudget = 120000) => add(`res.${id}`, "results", `Results panel ${label} > ${optRe}`, `${label} updates and Results settles`, inv, async x => {
    await x.toSummary();
    const c = await ctl(x, label, key); const now = c ? await x.readField(c) : "";
    if (c && optRe.test(now)) { const away = await x.chooseOption(c.loc, undefined, { other: now }); if (!away.ok) return { pass: false, observed: `no option away from "${now}" in [${away.options}]` }; await settleEdit(x, 120000); }
    const h0 = await x.hash(RC); const c0 = await x.caption();
    const r = await pickOpt(x, label, key, optRe); if (!r.ok) return { pass: false, observed: r.why };
    await firstEffect(x, c0, h0, r.p, `choose ${label} ${optRe.source}`); const ms = await x.changed(h0, null, 45000, RC);
    const settled = resultCaption
      ? await x.until(async () => resultCaption.test(await x.caption()), 120000, 100)
      : await settleEdit(x, 120000);
    const cap = await x.caption();
    return { pass: new RegExp(optRe, "i").test(r.shown) && settled >= 0 && (ms >= 0 || cap !== c0), settleMs: settled >= 0 ? settled : undefined, observed: `shows "${r.shown}" imageChanged after ${ms} ms; settled after ${settled} ms caption "${c0}" -> "${cap}"` };
  }, { timeout: 240000, settleBudgetMs: settleBudget });

  display("source-live", "Source", "source", /Live/, { 2: [121], 3: [132] });
  display("source-dead", "Source", "source", /Dead/, { 2: [122], 3: [131] });
  display("source-uls", "Source", "source", /ULS/, { 2: [122], 3: [131] });
  display("mode-modal", "Mode", "mode", /Modal/, { 2: [123], 3: [134] }, /^Mode \d+: .* Hz\b/);
  display("mode-buckling", "Mode", "mode", /Buckling/, { 2: [124], 3: [135, 150] }, /^Buckling mode \d+: (?:Factor )?-?\d/);
  display("mode-static", "Mode", "mode", /Static/, { 2: [], 3: [133] }, a.bootCaption);
  add("res.mode-return", "results", "Select Modal, Buckling, then Modal again", "Returning to Modal restores its first mode", { 2: [123, 124], 3: [134, 135] }, async x => {
    const observed = [];
    for (const [option, expected] of [[/Modal/, /^Mode 1: .* Hz\b/], [/Buckling/, /^Buckling mode 1: (?:Factor )?-?\d/], [/Modal/, /^Mode 1: .* Hz\b/]]) {
      const h0 = await x.hash(RC), c0 = await x.caption();
      const selected = await pickOpt(x, "Mode", "mode", option);
      if (!selected.ok) return { pass: false, observed: selected.why };
      await firstEffect(x, c0, h0, selected.p, `choose Mode ${expected.source.slice(0, 18)}`);
      const settled = await x.until(async () => expected.test(await x.caption()), 150000, 100);
      observed.push(`${selected.shown}: ${JSON.stringify(await x.caption())} after ${settled} ms`);
      if (settled < 0) return { pass: false, observed: observed.join(" | ") };
    }
    return { pass: true, observed: observed.join(" | ") };
  }, { fresh: true, timeout: 500000 });
  add("res.mode-index", "results", "Mode Modal, Mode Index 2", "Caption changes to mode 2", { 2: [125], 3: [136] }, async x => {
    const m = await pickOpt(x, "Mode", "mode", /Modal/);
    if (!m.ok) return { pass: false, observed: m.why };
    const ready = await x.until(async () => /^Mode 1: .* Hz\b/.test(await x.caption()), 150000, 100);
    if (ready < 0) return { pass: false, observed: `initial modal results did not settle: ${JSON.stringify(await x.caption())}` };
    const c = await ctl(x, "Mode Index", "mode-index"); if (!c) return { pass: false, observed: "Mode Index control missing" };
    const h0 = await x.hash(RC); const cap0 = await x.caption();
    const p = await probed(x, RESULT_FX, () => x.setField(c, 2));
    await firstEffect(x, cap0, h0, p, "Mode Index 2"); const ms = await x.changed(h0, null, 45000, RC);
    const settled = await x.until(async () => /^Mode 2: .* Hz\b/.test(await x.caption()), 200000, 100);
    const cap = await x.caption();
    await pickOpt(x, "Mode", "mode", /Static/).catch(() => {});
    return { pass: settled >= 0 && (ms >= 0 || cap !== cap0), settleMs: settled >= 0 ? settled : undefined, observed: `caption "${cap0}" -> "${cap}" after ${settled} ms; imageChanged after ${ms} ms` };
  }, { fresh: true, timeout: 420000, settleBudgetMs: 200000 });
  add("res.deformation-scale", "results", "Deformation Scale 500", "Deformation magnified: Results image changes", { 2: [126], 3: [148] }, async x => {
    const c = await ctl(x, "Deformation Scale", "deformation-scale"); if (!c) return { pass: false, observed: "control missing" };
    const h0 = await x.hash(RC), c0 = await x.caption(); const p = await probed(x, RESULT_FX, () => x.setField(c, 500)); await firstEffect(x, c0, h0, p, "Deformation Scale 500"); const ms = await x.changed(h0, null, 45000, RC);
    const doc = await docValue(x, "Deformation Scale", 500);
    const settled = await settleEdit(x, 120000); const cap = d === 3 ? await x.caption() : "";
    return { pass: ms >= 0 && settled >= 0 && same(await x.readField((await ctl(x, "Deformation Scale", "deformation-scale"))), 500) && doc.value === 500, settleMs: settled >= 0 ? settled : undefined, observed: `imageChanged after ${ms} ms, Inspection summary document value ${doc.value} (after ${doc.at} ms), caption settled after ${settled} ms "${cap}"` };
  }, { timeout: 300000, settleBudgetMs: 120000 });
  add("res.modal-count", "results", "Modal Count 4", "Value kept, re-solve completes", { 2: [135], 3: [146] }, async x => {
    const c = await ctl(x, "Modal Count", "modal-count"); if (!c) return { pass: false, observed: "control missing" };
    const p = await probed(x, RESULT_FX, () => x.setField(c, 4)); const landed = await x.until(async () => (await analysisValue(x, "Modal Count")) === 4, 30000, 100); if (landed >= 0) x.record(p.probe, "Modal Count 4", Date.now() - p.t);
    const doc = await docValue(x, "Modal Count", 4); const v = await x.readField((await ctl(x, "Modal Count", "modal-count"))); const s = await settleEdit(x);
    return { pass: same(v, 4) && landed >= 0 && doc.value === 4 && s >= 0, settleMs: s >= 0 ? s : undefined, observed: `value=${v} document value landed after ${landed} ms (Inspection summary ${doc.value}) solved after ${s} ms` };
  }, { timeout: 260000, settleBudgetMs: 120000 });
  add("res.buckling-count", "results", "Buckling Count 2", "Value kept, re-solve completes", { 2: [135], 3: [147] }, async x => {
    const c = await ctl(x, "Buckling Count", "buckling-count"); if (!c) return { pass: false, observed: "control missing" };
    const p = await probed(x, RESULT_FX, () => x.setField(c, 2)); const landed = await x.until(async () => (await analysisValue(x, "Buckling Count")) === 2, 30000, 100); if (landed >= 0) x.record(p.probe, "Buckling Count 2", Date.now() - p.t);
    const doc = await docValue(x, "Buckling Count", 2); const v = await x.readField((await ctl(x, "Buckling Count", "buckling-count"))); const s = await settleEdit(x);
    return { pass: same(v, 2) && landed >= 0 && doc.value === 2 && s >= 0, settleMs: s >= 0 ? s : undefined, observed: `value=${v} document value landed after ${landed} ms (Inspection summary ${doc.value}) solved after ${s} ms` };
  }, { timeout: 260000, settleBudgetMs: 120000 });

  add("res.step-forward", "playback", "Step +", "Results frame advances (image changes)", { 2: [127], 3: [138] }, async x => {
    const b = await tbtn(x, /^Step \+$/, "forward"); if (!b) return { pass: false, observed: "Step + missing" };
    const h0 = await x.hash(RC); const mark = x.mark(); const pr = await x.effect({ drew: true }, () => b.click(), { wait: 20000, verify: () => x.changed(h0, null, 20000, RC) }), ms = pr.v; if (ms >= 0) x.record(pr, "Step +", pr.harnessMs); const con = x.consoleSince(mark);
    return { pass: ms >= 0 && con.fatal === 0, observed: `imageChanged after ${ms} ms fatal=${con.fatal} ${con.fatalFirst.join("|")}` };
  }, { fresh: true });
  add("res.step-back", "playback", "Step - after Step +", "Frame goes back to the earlier image", { 2: [128], 3: [139] }, async x => {
    const f = await tbtn(x, /^Step \+$/, "forward"), b = await tbtn(x, /^Step [-−–]$/, "backward"); if (!f || !b) return { pass: false, observed: "Step buttons missing" };
    await x.stable(RC, 8000, 150); const h0 = await x.hash(RC); await f.click(); await x.changed(h0, null, 15000, RC); await x.stable(RC, 8000, 150); const h1 = await x.hash(RC);
    const pr = await x.effect({ drew: true }, () => b.click(), { wait: 8000, verify: () => x.equals(h0, 8000, RC) }), back = pr.v; if (back >= 0) x.record(pr, "Step -", pr.harnessMs); const h2 = await x.hash(RC);
    return { pass: h1 !== h0 && back >= 0, observed: `frames ${h0} -> ${h1} -> ${h2}; Step - returned to the start image after ${back} ms (back equals start: ${h2 === h0})` };
  });
  add("res.play-pause", "playback", "Play, sample 8 frames, Pause", "Animates (>=3 distinct frames), the Play toggle reads pressed (or the caption shows the play mark), a second click stops it and the frames freeze; no panic", { 2: [129], 3: [140] }, async x => {
    const p = await tbtn(x, /^Play$/, "play"); if (!p) return { pass: false, observed: "Play missing" };
    const mark = x.mark(); const h0 = await x.hash(RC); const pr = await x.effect({ drew: true }, () => p.click(), { wait: 5000, verify: () => x.changed(h0, null, 5000, RC) }), first = pr.v; if (first >= 0) x.record(pr, "Play", pr.harnessMs);
    const hs = await frames(x); const toggled = (await p.getAttribute("aria-pressed").catch(() => null)) === "true" || (await p.getAttribute("aria-checked").catch(() => null)) === "true" || /▶/.test(await x.caption());
    await p.click(); const stopped = await settlePlayback(x, false); await x.stable(RC, 6000, 200); const hp = await frames(x, 3); const con = x.consoleSince(mark);
    return { pass: first >= 0 && toggled && stopped && new Set(hs).size >= 3 && new Set(hp).size === 1 && con.fatal === 0, observed: `distinct=${new Set(hs).size} toggledOn=${toggled} stopped=${stopped} frozen=${new Set(hp).size === 1} fatal=${con.fatal} ${con.fatalFirst.join("|")}` };
  }, { timeout: 120000, fresh: true });
  add("res.readouts", "playback", "Play in Results window, read caption readouts", "Phase and Hz readouts update while playing and freeze on pause", { 2: [], 3: [145] }, async x => {
    const p = await tbtn(x, /^Play$/, "play"); if (!p) return { pass: false, observed: "Play missing" };
    if (!(await ensurePaused(x))) return { pass: false, observed: "could not reach the paused precondition" };
    const pr = await x.effect({ any: [{ drew: true }, { appears: "▶" }] }, () => p.click(), { wait: 20000, verify: async () => ((await settlePlayback(x, true)) ? 0 : -1) }), started = pr.v >= 0; if (started) x.record(pr, "Play", pr.harnessMs); const caps = []; for (let i = 0; i < 6; i++) { await x.page.waitForTimeout(700); caps.push(await x.caption()); }
    await p.click(); const stopped = await settlePlayback(x, false); const c1 = await x.caption(); const moved = await x.until(async () => (await x.caption()) !== c1, 1500, 100); const c2 = await x.caption();
    return { pass: started && stopped && new Set(caps).size >= 2 && moved < 0 && c1 === c2, observed: `started=${started} stopped=${stopped} distinct captions=${new Set(caps).size} frozen=${c1 === c2} sample="${caps[2]}"` };
  }, { skipIf: d !== 3, timeout: 120000 });
  add("res.space-toggle", "playback", "Space over Results window", "Playback toggles on (frames change)", { 2: [130], 3: [141] }, async x => {
    if (!(await ensurePaused(x))) return { pass: false, observed: "could not reach the paused precondition" };
    await x.page.evaluate(() => document.activeElement?.blur?.()); await x.hover(...a.resultsHover, 400); const pr = await x.effect({ any: [{ drew: true }, { appears: "▶" }] }, () => x.page.keyboard.press("Space"), { wait: 20000, verify: async () => ((await settlePlayback(x, true)) ? 0 : -1) });
    const started = pr.v >= 0; if (started) x.record(pr, "Space", pr.harnessMs); const hs = await frames(x); await x.page.keyboard.press("Space"); const stopped = await settlePlayback(x, false); await x.stable(RC, 4000, 200); const hp = await frames(x, 3);
    return { pass: started && stopped && new Set(hs).size >= 3 && new Set(hp).size === 1, observed: `started=${started} stopped=${stopped} distinct=${new Set(hs).size} frozenAfterSecondSpace=${new Set(hp).size === 1}` };
  }, { timeout: 120000 });
  add("res.speed", "playback", "Speed slider", "Value applied, playback still animates", { 2: [131], 3: [142] }, async x => {
    const c = await ctl(x, "Speed", "speed"); if (!c) return { pass: false, observed: "Speed control missing" };
    if (!(await ensurePaused(x))) return { pass: false, observed: "could not reach the paused precondition" };
    const v0 = await x.readField(c); const sl = await x.tag(c.loc); const sp = await probed(x, { field: { sel: sl, ne: v0 } }, () => x.setField(c, 2)); const landed = await x.until(async () => (await x.readField((await ctl(x, "Speed", "speed")))) !== v0, 5000, 40); if (landed >= 0) x.record(sp.probe, "Speed first key step", Date.now() - sp.t);
    const v1 = await x.readField((await ctl(x, "Speed", "speed")));
    const p = await tbtn(x, /^Play$/, "play"); let distinct = 0;
    if (p) { await p.click(); await settlePlayback(x, true); distinct = new Set(await frames(x, 6, 400)).size; await ensurePaused(x); }
    return { pass: landed >= 0 && (v1 !== v0 || same(v1, 2)) && distinct >= 2, observed: `speed ${v0} -> ${v1} after ${landed} ms; playback at that speed showed ${distinct} distinct frames` };
  });
  for (const [label, key, opts, inv] of [["Loop", "loop", ["Loop", "Ping-Pong", "Once"], { 2: [132], 3: [143] }], ["Waveform", "waveform", ["Ramp", "Sine"], { 2: [133], 3: [144] }]]) add(`res.${key}`, "playback", `${label} combobox`, `${opts.join(", ")} selectable and read back`, inv, async x => {
    const seen = [];
    try {
      for (const o of opts) { const r = await pickOpt(x, label, key, new RegExp(`^${o}$`, "i")); seen.push(`${o}:${r.ok ? r.shown : r.why}`); if (!r.ok || !new RegExp(o, "i").test(r.shown)) return { pass: false, observed: seen.join(" | ") }; }
      return { pass: true, observed: seen.join(" | ") };
    } finally { await pickOpt(x, label, key, new RegExp(`^${opts[0]}$`, "i")).catch(() => {}); }
  });
  add("res.phase", "playback", "Phase slider to 0.5", "Phase set (readback) and Results image changes", { 2: [134], 3: [137] }, async x => {
    const c = await ctl(x, "Phase", "phase"); if (!c) return { pass: false, observed: "Phase control missing" };
    const h0 = await x.hash(RC); const v0 = await x.readField(c); const p = await probed(x, { drew: true }, () => x.setField(c, 0.5)); const ms = await x.changed(h0, null, 20000, RC); if (ms >= 0) x.record(p.probe, "Phase first key step", Date.now() - p.t);
    const reached = await x.until(async () => same(await x.readField((await ctl(x, "Phase", "phase"))), 0.5), 5000, 40); const v1 = await x.readField((await ctl(x, "Phase", "phase")));
    return { pass: ms >= 0 && reached >= 0 && same(v1, 0.5) && !same(v0, 0.5), observed: `phase ${v0} -> ${v1} (wanted 0.5, reached after ${reached} ms) imageChanged after ${ms} ms` };
  });
  add("res.caption-static", "results", "Results window caption", "Static caption present and not overlapping (non-empty, not Pending)", { 2: [136], 3: [149] }, async x => {
    await ensurePaused(x); const c = await x.caption(); return { pass: a.bootCaption.test(c) && !a.pending.test(c), observed: JSON.stringify(c) };
  });
  add("res.resolve-after-edit", "results", "Edit node X, then wait", "Caption goes Pending/Preparing, then back to a converged caption", { 2: [137], 3: [152] }, async x => {
    const e = await x.editField(a.rows.node, "X", { keys: ["node.x"], value: 6.5, group: "Nodes" });
    const pend = await x.until(async () => a.pending.test(await x.caption()), 20000, 40); const s = await x.solved(250000);
    return { pass: e.pass && s >= 0, settleMs: s >= 0 ? s : undefined, effectMs: e.effectMs, observed: `${e.observed}; pending seen after ${pend} ms; solved after ${s} ms; caption=${JSON.stringify(await x.caption())}` };
  }, { timeout: 420000, settleBudgetMs: 120000 });
  add("res.error-caption", "results", "Material Young's Modulus 0 (invalid material), then restore", "Guard refuses the invalid modulus (field keeps its value), the caption returns to a solved one, app alive, restore re-solves", { 2: [], 3: [151] }, async x => {
    const mark = x.mark();
    const e = await x.editField(a.rows.material, "Young's Modulus", { keys: ["material.e"], value: 0, group: "Materials", refuse: true, max: 20000 });
    const kept = e.pass;
    const back = await x.solved(120000); const cap = await x.caption();
    const r = await x.editField(a.rows.material, "Young's Modulus", { keys: ["material.e"], value: 210000000000, group: "Materials", stay: true });
    const s = await x.solved(250000); const con = x.consoleSince(mark);
    return { pass: kept && back >= 0 && r.pass && s >= 0 && con.fatal === 0, observed: `refusedKept=${kept}; ${e.observed}; solved again after ${back} ms "${cap}"; valid edit ${r.pass} ${r.observed}; re-solved ${s} ms; fatal=${con.fatal} ${con.fatalFirst.join("|")}` };
  }, { skipIf: d !== 3, timeout: 600000 });
  add("res.stability", "results", "Six node edits with undo cycles", "Results re-solve each time (<= 250 s), no panic", { 2: [], 3: [153] }, async x => {
    const mark = x.mark(); const seen = [];
    for (let i = 0; i < 6; i++) { const e = await x.editField(a.rows.node, "X", { keys: ["node.x"], value: 5 + i * 0.25, group: "Nodes" }); if (i % 2) { await x.page.mouse.move(...a.wheel); await x.page.keyboard.press("Control+z"); } const s = await x.solved(250000); seen.push(`${i}:${e.pass}/${s}`); if (s < 0) break; }
    const con = x.consoleSince(mark);
    return { pass: seen.length === 6 && seen.every(s => !/\/-1$/.test(s)) && con.fatal === 0, observed: `${seen.join(" ")} fatal=${con.fatal} ${con.fatalFirst.join("|")}` };
  }, { skipIf: d !== 3, timeout: 1800000 });
  return K.filter(k => !k.skipIf);
}

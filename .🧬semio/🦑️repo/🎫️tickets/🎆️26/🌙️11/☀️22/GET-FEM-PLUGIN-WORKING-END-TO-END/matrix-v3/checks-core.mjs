/** 🧪 Core checks of the v3 matrix: shell, windows, language, roles, examples, utilities, selection, delete/history, import/export, clipboard. */
import { writeFileSync, statSync } from "node:fs";
import { CAMERA_FRAME_BUDGET_MS, CAMERA_LONG_TASK_MS } from "./budgets.mjs";
import { esc, zoomEffect, zoomReturn } from "./lib.mjs";

const SKIP = (why) => ({ pass: null, observed: `SKIP: ${why}` });
const sum = o => Object.values(o ?? {}).reduce((a, b) => a + b, 0);
export const mk = (id, area, action, expected, inv, run, o = {}) => ({ id, area, action, expected, inv, run, ...o });

export function coreChecks(a) {
  const d = a.dim, K = [];
  const add = (...args) => K.push(mk(...args));
  const READY = { Artifact: { metric: { name: "count", arg: "[role=tree]", op: "gt", n: "base" } }, Results: { metric: { name: "count", arg: '[id*="-play-results"]', op: "gt", n: "base" } }, History: { appears: "Commit Checkpoint" }, Settings: { appears: "\\bDriver\\b" }, Command: { metric: { name: "count", arg: '[id^="command.category."]', op: "gt", n: "base" } } };
  const openPanel = async (x, name, ready, ms = 8000) => { await x.panel(name, false); return x.timed(() => x.btn(name).first().click({ timeout: 8000 }), async () => (await x.isPressed(name)) === true && await ready(), { ms, fx: READY[name], label: `open ${name}` }); };
  const tabs = (op) => ({ metric: { name: "rows", arg: { sel: "[role=tab]", re: "^Results" }, op, n: "base" } });
  const SEL = (op, n) => ({ sel: { op, n } });
  const clicked = async (x, at, mod, spec, step, verify, ms = 10000, hover = 1500) => {
    await x.hoverClick(...at, { mod, fx: spec, hover }); const r = await x.fxAfter(() => x.until(verify, ms, 40), { wait: ms });
    if (r.v >= 0) x.record(r.probe, step, r.harnessMs); return r.v;
  };
  const afterUp = async (x, step, verify, ms = 25000) => { const r = await x.fxAfter(() => x.until(verify, ms, 40), { wait: ms }); if (r.v >= 0) x.record(r.probe, step, r.harnessMs); return r.v; };
  const dist2 = (p, q) => Math.hypot(p[0] - q[0], p[1] - q[1]);

  add("shell.editor-role", "shell", "Boot: Role group", "Editor role pressed, editing UI (Actions, Utilities) shown", { 2: [1], 3: [1] }, async x => {
    const pressed = await x.isPressed("Editor");
    const actions = await x.modelPanel().getByRole("button", { name: /^Actions/ }).count();
    const utils = await x.modelPanel().getByRole("button", { name: /^Utilities/ }).count();
    return { pass: pressed === true && actions > 0 && utils > 0, observed: `Editor pressed=${pressed} Actions=${actions} Utilities=${utils}` };
  }, { static: true });
  add("shell.model-window", "shell", "Window Model at boot", "Model tab, tabpanel and view drawn (more than 4 distinct colours)", { 2: [2], 3: [2] }, async x => {
    const tab = await x.page.getByRole("tab", { name: "Model" }).count(), view = await x.page.locator(`[aria-label="${a.viewLabel}"]`).count();
    const colors = await x.drawn();
    return { pass: tab > 0 && view > 0 && colors > 4, observed: `tab=${tab} view=${view} distinctColors=${colors}` };
  }, { static: true });
  add("shell.results-window", "shell", "Window Results at boot", "Results tab, tabpanel and view drawn, caption shown", { 2: [3], 3: [3] }, async x => {
    const tab = await x.page.getByRole("tab", { name: "Results" }).count();
    const colors = await x.drawn(a.resultsClip), cap = await x.caption();
    return { pass: tab > 0 && colors > 4 && !!cap, observed: `tab=${tab} distinctColors=${colors} caption=${JSON.stringify(cap)}` };
  }, { static: true });
  add("shell.default-layout", "shell", "Boot layout", "Model tab left of Results tab", { 2: [], 3: [4] }, async x => {
    const t = await x.tabs(), xm = Number((t.find(s => /^Model@/.test(s)) ?? "@9999").split("@")[1]), xr = Number((t.find(s => /^Results@/.test(s)) ?? "@-1").split("@")[1]);
    return { pass: xm < xr, observed: `tabs=${t.join(",")}` };
  }, { static: true });
  add("shell.artifact-panel", "shell", "Bottom bar Artifact", "Workbench tree with group headers and counts", { 2: [4, 85], 3: [5, 124] }, async x => {
    const ms = await openPanel(x, "Artifact", async () => (await x.artTree().count()) > 0);
    const found = []; for (const g of a.groups) found.push(`${g}=${await x.groupCount(g)}`);
    return { pass: ms >= 0 && found.every(s => !/=null$/.test(s)), observed: `opened in ${ms} ms; ${found.join(" ")}` };
  });
  add("shell.artifact-chrome", "shell", "Open Artifact, hit-test window chrome", "Model tab Focus and Close buttons stay reachable (not covered by the panel)", { 2: [5], 3: [] }, async x => {
    await x.panel("Artifact", true);
    const res = [];
    for (const n of ["Focus", "Close"]) {
      const b = x.winButtons("Model").getByRole("button", { name: n, exact: true }).first();
      const ok = (await b.count()) ? await b.evaluate(el => { const r = el.getBoundingClientRect(); const t = document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2); return !!t && (el.contains(t) || t.contains(el)); }) : false;
      res.push(`${n}=${ok}`);
    }
    return { pass: res.every(s => /true/.test(s)), observed: res.join(" ") };
  }, { static: true });
  add("shell.inspection-panel", "shell", "Tree row select, Inspection panel", "Entity form shown for the selected node", { 2: [6], 3: [6] }, async x => {
    const r = await x.selectRow(a.rows.node, { group: "Nodes", lat: true });
    const t = await x.insp();
    return { pass: r.ok && !r.sel.summary, observed: `select ok=${r.ok} in ${r.ms} ms inspection="${t.slice(0, 140)}"` };
  });
  add("shell.summary", "shell", "Nothing selected", "Summary lists schema and entity counts", { 2: [84], 3: [55] }, async x => {
    const c = await x.counts();
    return { pass: !!c && Object.keys(c).length >= 5, observed: JSON.stringify(c) };
  }, { static: true });
  add("shell.results-panel", "shell", "Bottom bar Results", "Display, Playback and Analysis controls present", { 2: [7], 3: [7] }, async x => {
    const ms = await openPanel(x, "Results", async () => /Deformation Scale/.test(await x.text()));
    const need = ["Source", "Mode", "Mode Index", "Step", "Step +", "Speed", "Loop", "Waveform", "Modal Count", "Buckling Count", "Deformation Scale"];
    const t = await x.text();
    const present = []; for (const n of need) { if (new RegExp(esc(n)).test(t) || await x.page.getByRole("button", { name: n }).count() || await x.page.getByRole("combobox", { name: n }).count() || await x.page.getByRole("spinbutton", { name: n }).count()) present.push(n); }
    const missing = need.filter(n => !present.includes(n));
    return { pass: ms >= 0 && missing.length === 0 && /Play|Pause/.test(t), observed: `opened in ${ms} ms; missing=[${missing}] hasPlay=${/Play|Pause/.test(t)}` };
  });
  add("shell.history-panel", "shell", "Bottom bar History", "Actions (Undo, Redo, Commit Checkpoint, Create Alternative) and Commands lists", { 2: [8], 3: [48, 54] }, async x => {
    const hist = () => x.page.getByRole("tree").filter({ hasText: /Commit Checkpoint/ }).last();
    const ms = await openPanel(x, "History", async () => (await hist().count()) > 0);
    const t = await hist().innerText().catch(() => "");
    const need = ["Undo", "Redo", "Commit Checkpoint", "Create Alternative", "Commands"];
    const miss = need.filter(n => !new RegExp(esc(n), "i").test(t));
    return { pass: ms >= 0 && miss.length === 0, observed: `opened in ${ms} ms; missing=[${miss}] text="${t.replace(/\n/g, "|").slice(0, 200)}"` };
  });
  add("shell.settings-panel", "shell", "Top Settings", "Driver, General, App sections", { 2: [9], 3: [164] }, async x => {
    const ms = await openPanel(x, "Settings", async () => /\bDriver\b/.test(await x.text()));
    const t = await x.text(); const miss = ["Driver", "General", "App"].filter(n => !new RegExp(`\\b${n}\\b`).test(t));
    await x.panel("Settings", false);
    return { pass: ms >= 0 && miss.length === 0, observed: `opened in ${ms} ms; missing=[${miss}]` };
  });
  add("shell.command-menu", "shell", "Top Command", "Menu with Layout, Appearance, Language tabs (App tab only in dev builds: recorder command)", { 2: [14], 3: [168] }, async x => {
    const ms = await openPanel(x, "Command", async () => x.page.locator('[id^="command.category."]').first().isVisible().catch(() => false));
    const t = await x.text(); const miss = ["Layout", "Appearance", "Language"].filter(n => !new RegExp(`\\b${n}\\b`).test(t));
    await x.panel("Command", false);
    return { pass: ms >= 0 && miss.length === 0, observed: `opened in ${ms} ms; missing=[${miss}]` };
  });
  add("shell.command-locale", "shell", "Command > Set Locale", "Locale picker input has non-zero size and is usable", { 2: [], 3: [169] }, async x => {
    const rowId = await x.commandRow(/^Set Locale/); if (!rowId) { await x.panel("Command", false); return { pass: false, observed: "no Set Locale row in the Command panel" }; }
    const row = x.page.locator(`[id="${rowId}"]`).first(), input = x.page.locator(`[id="${rowId}.arg.locale.input"]`).first();
    const ms = (await input.count()) ? 0 : await x.timed(() => x.press(row), async () => (await input.count()) > 0, { ms: 4000, fx: { metric: { name: "count", arg: `[id="${rowId}.arg.locale.input"]`, op: "gt", n: "base" } }, label: "open locale picker" });
    const box = await input.boundingBox().catch(() => null);
    await x.panel("Command", false);
    return { pass: !!box && box.width > 4 && box.height > 4, observed: `${rowId} input box=${JSON.stringify(box)} after ${ms} ms` };
  }, { skipIf: d !== 3 });
  add("shell.fullscreen", "shell", "Top Fullscreen button", "document.fullscreenElement set, then cleared by second click", { 2: [13], 3: [163] }, async x => {
    const e1 = await x.timed(() => x.btn(/^Fullscreen$/, false).first().click(), () => x.page.evaluate(() => !!document.fullscreenElement), { ms: 8000 });
    const e2 = await x.timed(() => x.btn(/^(Exit )?Fullscreen$/, false).first().click(), () => x.page.evaluate(() => !document.fullscreenElement), { ms: 8000 });
    return { pass: e1 >= 0 && e2 >= 0, observed: `fullscreen on after ${e1} ms, off after ${e2} ms` };
  }, { interactiveMs: 800 });

  const resultsTabs = x => x.page.getByRole("tab", { name: "Results" }).count();
  add("win.focus", "windows", "Model window Focus", "Results tab removed, Model tab and view kept, drawn and wider than before", { 2: [11], 3: [41, 162] }, async x => {
    await x.panel("Artifact", false); await x.panel("Inspection", false); await x.panel("History", false); await x.panel("Results", false);
    await x.layoutSettled(); const before = await resultsTabs(x), v0 = await x.viewCenter();
    const ms = await x.timed(() => x.winButtons("Model").getByRole("button", { name: "Focus", exact: true }).click({ timeout: 8000 }), async () => (await resultsTabs(x)) === 0, { ms: 6000, fx: tabs("lt"), label: "focus Model" });
    await x.layoutSettled(); const v1 = await x.viewCenter();
    const modelTab = await x.page.getByRole("tab", { name: "Model" }).count(), view = await x.page.locator(`[aria-label="${a.viewLabel}"]`).count(), colors = await x.drawn({ x: v1.cx - v1.width / 2, y: v1.cy - v1.height / 2, width: v1.width, height: v1.height });
    return { pass: before > 0 && ms >= 0 && modelTab > 0 && view > 0 && colors > 4 && v1.width > v0.width * 1.2, observed: `Results tabs ${before} -> ${await resultsTabs(x)} after ${ms} ms; Model tab=${modelTab} view=${view} colors=${colors}; view width ${Math.round(v0.width)} -> ${Math.round(v1.width)}` };
  }, { fresh: true });
  add("win.focus-restore", "windows", "Focus again", "Both windows back, Model view narrower again", { 2: [11], 3: [41] }, async x => {
    const v0 = await x.viewCenter();
    const ms = await x.timed(() => x.winButtons("Model").getByRole("button", { name: /Focus|Restore|Unfocus/ }).first().click({ timeout: 8000 }), async () => (await resultsTabs(x)) > 0, { ms: 6000, fx: tabs("gt"), label: "restore windows" });
    await x.layoutSettled(); const v1 = await x.viewCenter();
    return { pass: ms >= 0 && v1.width < v0.width * 0.9, observed: `Results tabs=${await resultsTabs(x)} after ${ms} ms; tabs=${(await x.tabs()).join(",")}; view width ${Math.round(v0.width)} -> ${Math.round(v1.width)}` };
  });
  add("win.close", "windows", "Results window Close", "Results window removed", { 2: [10], 3: [160] }, async x => {
    const before = await x.tabs();
    const ms = await x.timed(() => x.winButtons("Results").getByRole("button", { name: "Close", exact: true }).click({ timeout: 8000 }), async () => (await x.tabs()).length < before.length, { ms: 6000, fx: tabs("lt"), label: "close Results" });
    const after = await x.tabs();
    return { pass: ms >= 0 && after.length < before.length, observed: `${before.join(",")} -> ${after.join(",")} after ${ms} ms` };
  });
  add("win.reset-panels", "windows", "Command > Layout > Reset panels", "Closed Results window restored", { 2: [12], 3: [] }, async x => {
    await openPanel(x, "Command", async () => x.page.locator('[id="command.os.os.resetDock"]').first().count());
    const reset = x.page.locator('[id="command.os.os.resetDock"]').first(); await x.revealCommandList(reset);
    let ms = await x.timed(() => reset.click({ timeout: 6000 }), async () => (await resultsTabs(x)) > 0, { ms: 5000, fx: tabs("gt"), label: "reset panels" });
    if (ms < 0) { ms = await x.timed(() => x.btn(/Reset panels/, false).first().click({ timeout: 4000 }).catch(() => {}), async () => (await resultsTabs(x)) > 0, { ms: 5000, fx: tabs("gt"), label: "reset panels" }); }
    return { pass: ms >= 0, observed: `Results tabs=${await resultsTabs(x)} after ${ms} ms; tabs=${(await x.tabs()).join(",")}` };
  });
  add("win.reopen-display", "windows", "Display panel: drag window entry back", "Closed window returns", { 2: [], 3: [161] }, async x => {
    await x.panel("Settings", false);
    if ((await resultsTabs(x)) > 0) { await x.winButtons("Results").getByRole("button", { name: "Close", exact: true }).click().catch(() => {}); await x.until(async () => (await resultsTabs(x)) === 0, 6000, 40); }
    await x.panel("Display", true);
    const entry = x.page.getByRole("button", { name: /^Results Reorder$/ }).first();
    await x.until(async () => (await entry.count()) > 0, 4000, 40);
    if (!(await entry.count())) return { pass: false, observed: "no Results section in the Display Windows tree" };
    const leafOf = () => entry.locator("xpath=ancestor::*[@role='tree'][1]").getByRole("treeitem").filter({ hasText: /^Results$/ }).first();
    if (!(await leafOf().count())) { await entry.click(); await x.until(async () => (await leafOf().count()) > 0, 3000, 40); }
    const b = await leafOf().boundingBox();
    if (!b) return { pass: false, observed: "Results section has no draggable window entry" };
    await x.rawDrag(b.x + b.width / 2, b.y + b.height / 2, 1500, 500, { fxUp: tabs("gt") });
    const t = Date.now(), probe = await x.fxWait(8000); const ms = await x.until(async () => (await resultsTabs(x)) > 0, 8000, 40); if (ms >= 0) x.record(probe, "drop window entry", Date.now() - t);
    return { pass: ms >= 0, observed: `Results tabs=${await resultsTabs(x)} after ${ms} ms past the drop; tabs=${(await x.tabs()).join(",")}; single first drag` };
  });

  add("lang.de", "language", "Settings > Language > Deutsch", "All UI labels German, English main labels gone", { 2: [15], 3: [165] }, async x => {
    const ms = x.lat(await x.setLanguage("Deutsch"));
    const t = await x.text(); const german = [...new Set((t.match(new RegExp(a.german.source, "gi")) ?? []).map(s => s.toLowerCase()))];
    const english = [...new Set(t.match(/\b(Inspection|Utilities|History|Results|Command)\b/g) ?? [])];
    return { pass: ms >= 0 && german.length >= 2 && english.length <= 1, observed: `german=${german} englishLeft=${english} switched after ${ms} ms` };
  }, { fresh: true, after: async x => x.setLanguage("English").catch(() => {}) });
  add("lang.en", "language", "Settings > Language > English", "English labels return", { 2: [15], 3: [165] }, async x => {
    const ms = x.lat(await x.setLanguage("English"));
    const ok = ms >= 0 && await x.until(async () => (await x.btn("Inspection").count()) > 0 || /Inspection/.test(await x.text()), 6000, 40) >= 0;
    return { pass: ok, observed: `Inspection label back=${ok} after ${ms} ms` };
  });
  add("theme.dark", "settings", "Settings > Appearance > Dark, then System", "Page becomes dark (dark pixel share rises) and is restored", { 2: [16], 3: [166] }, async x => {
    const full = { x: 0, y: 0, width: 1600, height: 1000 };
    const share = async () => { const t = await x.analyze(full, "r+g+b<330"); return t.n / (t.width * t.height); };
    await x.panel("Settings", true);
    const cb = x.page.getByRole("combobox", { name: /^(Appearance|Erscheinungsbild)$/ }).first();
    await x.until(async () => (await cb.count()) > 0, 6000, 40); if (!(await cb.count())) return { pass: false, observed: "Appearance combobox missing" };
    await x.stable({ x: 0, y: 0, width: 1600, height: 1000 }, 4000, 150); const s0 = await share();
    const t1 = Date.now(); const r1 = await x.chooseOption(cb, /^Dark$/i); const m1 = await x.until(async () => (await share()) > s0 + 0.3, 8000, 40); const e1 = m1 < 0 ? -1 : Date.now() - t1; x.lat(e1); const s1 = await share();
    const t2 = Date.now(); const r2 = await x.chooseOption(x.page.getByRole("combobox", { name: /^(Appearance|Erscheinungsbild)$/ }).first(), /^System$/i); const m2 = await x.until(async () => Math.abs((await share()) - s0) < 0.15, 8000, 40); const e2 = m2 < 0 ? -1 : Date.now() - t2; x.lat(e2); const s2 = await share();
    return { pass: r1.ok && r2.ok && m1 >= 0 && m2 >= 0 && s1 > s0 + 0.3 && Math.abs(s2 - s0) < 0.15, observed: `options=[${r1.options}] dark share ${s0.toFixed(2)} -> ${s1.toFixed(2)} (after ${e1} ms) -> restored ${s2.toFixed(2)} (after ${e2} ms)` };
  }, { interactiveMs: 1500 });

  add("role.viewer-editor", "roles", "Role Viewer, then Editor", "Viewer layout (no Inspection, Results, enabled Utilities or editing action; the palette keeps only the read-only Copy and document transfer verbs), then Editor restores editing UI", { 2: [20, "V2D-01", "V2D-02", "V2D-03", "V2D-07"], 3: [158, 159, "V3D-01", "V3D-02", "V3D-03"] }, async x => {
    await x.panel("Inspection", false); await x.panel("History", false);
    const switchMs = await x.timed(() => x.btn("Viewer").first().click(), async () => (await x.isPressed("Viewer")) === true && (await x.page.getByRole("tab", { name: "Results" }).count()) === 0, { ms: 20000, fx: { pressed: { sel: await x.tag(x.btn("Viewer").first()) }, ...tabs("lt") }, label: "switch to Viewer" });
    const v = { pressed: await x.isPressed("Viewer"), results: await x.page.getByRole("tab", { name: "Results" }).count(), insp: await x.page.getByRole("button", { name: "Inspection", exact: true }).count() };
    const utilBtn = x.page.getByRole("button", { name: /^Utilities/ }); v.utilsEnabled = (await utilBtn.count()) > 0 && await utilBtn.first().isEnabled();
    const actionsBtn = x.page.getByRole("button", { name: /^Actions/ }); let items = [];
    if (await actionsBtn.count()) {
      await actionsBtn.first().click(); await x.until(async () => (await x.modelPanel().getByRole("treeitem").count()) > 0, 4000, 40);
      items = (await x.modelPanel().getByRole("treeitem").allTextContents()).map(t => t.trim());
      await actionsBtn.first().click(); await x.until(async () => (await x.modelPanel().getByRole("treeitem").count()) === 0, 3000, 40);
    }
    const READ_ONLY = ["Copy", "Export Document", "Import Document…", "Dokument exportieren", "Dokument importieren…", "Kopieren"];
    v.editing = items.filter(t => !READ_ONLY.includes(t));
    const edBtn = x.btn("Editor").first(); const disabled = await edBtn.isDisabled().catch(() => true);
    if (!disabled) { await edBtn.click(); await x.until(async () => (await x.isPressed("Editor")) === true && (await x.page.getByRole("button", { name: /^Actions/ }).count()) > 0, 60000, 500); }
    const e = { pressed: await x.isPressed("Editor"), actions: await x.page.getByRole("button", { name: /^Actions/ }).count() };
    return { pass: switchMs >= 0 && v.pressed === true && v.editing.length === 0 && !v.utilsEnabled && v.results === 0 && v.insp === 0 && !disabled && e.pressed === true && e.actions > 0, observed: `viewer switched after ${switchMs} ms ${JSON.stringify(v)} palette=[${items}] editorDisabled=${disabled} editor=${JSON.stringify(e)}` };
  }, { fresh: true });

  const EXAMPLE_BUDGET = { Demo: [30000, 120000], "Concrete Forest": [60000, 180000], House: [90000, 240000] };
  const switchExample = async (x, ex) => {
    const cb = x.page.getByRole("combobox", { name: "Example" }).first(), c0 = await x.counts(), solveTimeout = ex === "House" ? 400000 : 200000;
    if (((await cb.textContent()) ?? "").trim() === ex) { const solved = await x.solved(solveTimeout); return { ok: sum(c0) > 0 && solved >= 0, already: true, c0, c1: c0, effect: 0, solved, options: [], shown: ex }; }
    const t = Date.now(), r = await x.chooseOption(cb, new RegExp(`^${esc(ex)}$`));
    if (!r.ok) return { ok: false, missing: true, options: r.options, c0 };
    const installed = await x.until(async () => {
      const label = ((await cb.textContent()) ?? "").trim(), counts = await x.counts();
      return label === ex && sum(counts) > 0 && JSON.stringify(counts) !== JSON.stringify(c0);
    }, ex === "House" ? 150000 : 120000, 200);
    const effect = installed < 0 ? -1 : Date.now() - t, shown = ((await cb.textContent()) ?? "").trim(), c1 = await x.counts();
    const solved = installed < 0 ? -1 : await x.solved(solveTimeout);
    return { ok: installed >= 0 && solved >= 0, c0, c1, effect, installed, solved, options: r.options, shown };
  };
  for (const ex of a.examples) {
    const [firstMs, settleMs] = EXAMPLE_BUDGET[ex] ?? [60000, 180000];
    add(`example.${ex.toLowerCase().replace(/ /g, "-")}`, "examples", `Open example ${ex}`, `${ex} loaded with its entity roster and settled results`, d === 2 ? { 2: [18, 109, 138].slice(0, 2) } : { 3: ex === "Demo" ? [114, 154, 155] : ex === "House" ? [114, 156] : [115, 157] }, async x => {
      const r = await switchExample(x, ex);
      if (r.missing) return { pass: false, observed: `option ${ex} missing in [${r.options}]` };
      return { pass: r.ok, effectMs: r.effect >= 0 ? r.effect : undefined, settleMs: r.solved >= 0 ? r.solved : undefined, observed: `${r.already ? "already loaded" : `combobox="${r.shown}" options=[${r.options}]`} counts ${JSON.stringify(r.c0)} -> ${JSON.stringify(r.c1)} installed after ${r.effect} ms, solved ${r.solved} ms after that; caption=${JSON.stringify(await x.caption())}` };
    }, { timeout: ex === "House" ? 600000 : 360000, slow: ex !== "Demo", fresh: ex === "Demo", interactiveMs: firstMs, settleBudgetMs: settleMs });
  }
  add("example.no-example-then-demo", "examples", "Example > No example, then Demo", "Model cleared (0 nodes), then Demo restored and Results recover", { 2: [19], 3: [154] }, async x => {
    const cb = x.page.getByRole("combobox", { name: "Example" }).first();
    const demo = await x.counts();
    const t0 = Date.now(); const r0 = await x.chooseOption(cb, /^No example$/i);
    const clearedMs = await x.until(async () => { const c = await x.counts(); return !!c && (c.Nodes ?? 0) === 0; }, 90000, 200); const clearedAt = clearedMs < 0 ? -1 : Date.now() - t0;
    const c0 = await x.counts(); const cleared = clearedMs >= 0;
    const t1 = Date.now(); const r1 = await x.chooseOption(cb, /^Demo$/);
    const restoredMs = await x.until(async () => { const c = await x.counts(); return !!c && JSON.stringify(c) === JSON.stringify(demo); }, 90000, 200); const restoredAt = restoredMs < 0 ? -1 : Date.now() - t1;
    const c1 = await x.counts(); const solved = await x.solved(200000);
    return { pass: r0.ok && r1.ok && cleared && restoredMs >= 0 && solved >= 0, effectMs: Math.max(clearedAt, restoredAt), settleMs: solved, observed: `Demo=${JSON.stringify(demo)} cleared=${cleared} after ${clearedAt} ms (${JSON.stringify(c0)}) restored=${restoredMs >= 0} after ${restoredAt} ms (${JSON.stringify(c1)}) solved=${solved} caption=${JSON.stringify(await x.caption())}` };
  }, { timeout: 420000, fresh: true, interactiveMs: 30000, settleBudgetMs: 120000 });
  add("example.listing", "examples", "Example combobox open", `Lists No example, ${a.examples.join(", ")} and not Demo Session`, { 2: [18], 3: [154] }, async x => {
    const pr = await x.effect({ metric: { name: "count", arg: "[role=option]", op: "gt", n: "base" } }, () => x.options(x.page.getByRole("combobox", { name: "Example" }).first()), { wait: 5000 }), o = pr.out, ms = x.record(pr, "open Example list", pr.harnessMs); await x.page.keyboard.press("Escape");
    const miss = a.examples.filter(e => !o.includes(e)), session = o.filter(s => /demo.?session|demo-sitzung/i.test(s));
    return { pass: miss.length === 0 && o.some(s => /no example/i.test(s)) && session.length === 0, observed: `options=[${o}] missing=[${miss}] demoSession=[${session}] opened in ${ms} ms (U7: Demo Session stays unlisted)` };
  }, { interactiveMs: 500 });

  if (d === 2) {
    add("util.direct-select-armed", "utilities", "Open Utilities at boot", "Direct Select shown pressed (implicit default)", { 2: [21], 3: [] }, async x => {
      await x.utilsOpen(); const p = await x.pressedTools();
      return { pass: p.includes("Direct Select"), observed: `pressed=[${p}]` };
    }, { fresh: true, static: true });
    add("util.direct-click", "utilities", "Direct Select: click node", "Node selected", { 2: [22, 32], 3: [] }, async x => {
      await x.util("Direct Select").catch(() => {}); await x.toSummary();
      const r = await x.pickAt(a.nodeA, { lat: true }); const s = await x.selection();
      return { pass: r.ok && s.n === 1, observed: `pick=${JSON.stringify(r)} selection=${JSON.stringify(s)}` };
    });
  }

  const b64 = (x, clip = a.modelClip) => x.b64(clip);
  add("util.hover-highlight", "selection", "Hover over entity, then leave", "Model image changes at the entity (highlight) within the budget and returns to the empty-canvas image when the pointer leaves", { 2: [40], 3: [25] }, async x => {
    await x.toSummary(); const tree = { x: 0, y: 30, width: 300, height: 900 }, seen = [];
    for (const spot of [a.nodeA.at, a.nodeB.at, a.nodeC.at]) {
      await x.hover(...a.empty, 800); const h0 = await x.hash(), t0 = await x.hash(tree), e0 = await b64(x);
      await x.fxArm({ any: [{ drew: true }, { changed: "[role=tree]" }] }, { from: "move" }); const t = Date.now(); await x.page.mouse.move(...spot);
      const hv = await x.fxAfter(() => x.until(async () => (await x.hash()) !== h0 || (await x.hash(tree)) !== t0, 4000, 30), { wait: 4000 }); await x.fxOff(); const ms = hv.v;
      if (ms < 0) { seen.push(`${spot}: no change within 4 s`); continue; }
      x.record(hv.probe, "hover entity", hv.harnessMs); await x.stable(a.modelClip, 3000, 100);
      const viewHit = (await x.hash()) !== h0, treeHit = (await x.hash(tree)) !== t0;
      const diff = viewHit ? await x.diffShots(e0, await b64(x)) : { n: 0 };
      const near = diff.n > 0 && dist2([a.modelClip.x + diff.cx, a.modelClip.y + diff.cy], spot) <= 80;
      await x.page.mouse.move(...a.empty);
      const back = await x.until(async () => (await x.hash()) === h0 && (await x.hash(tree)) === t0, 4000, 60);
      seen.push(`${spot}: viewport ${viewHit ? `changed (${diff.n} px, near entity=${near})` : "same"}, tree ${treeHit ? "changed" : "same"}, first change after ${ms} ms, cleared on leave=${back >= 0}`);
      if ((viewHit ? near : treeHit) && back >= 0) return { pass: true, observed: seen.join("; ") };
    }
    return { pass: false, observed: seen.join("; ") };
  });
  add("sel.click-replace", "selection", "Click entity A then entity B", "Selection replaced: only B selected", { 2: [32], 3: [14] }, async x => {
    await x.toSummary(); const A = await x.pickAt(a.nodeA); const idA = (await x.selIds())[0]; const B = await x.pickAt(a.nodeB, { differs: true, lat: true }); const s = await x.selection(); const ids = await x.selIds();
    return { pass: A.ok && B.ok && s.n === 1 && ids.length === 1 && ids[0] !== idA, observed: `A=${A.ok}(${idA}) B=${B.ok} in ${B.effectMs} ms (harness ${B.harnessMs} ms, down-to-shown ${B.downToShownMs} ms) selected=[${ids}] selection=${JSON.stringify(s)}` };
  });
  add("sel.shift-additive", "selection", "Pick A, Shift+click B", "A kept and B added (selection lists both)", { 2: [33], 3: [29] }, async x => {
    await x.toSummary(); await x.pickAt(a.nodeB); const idB = (await x.selIds())[0]; await x.toSummary();
    await x.pickAt(a.nodeA); const idA = (await x.selIds())[0]; const ms = await clicked(x, a.nodeB.at, "Shift", SEL("gte", 2), "shift+click B", async () => { const i = await x.selIds(); return i.length >= 2 && i.includes(idA); }); const s = await x.selection(); const ids = await x.selIds();
    return { pass: ms >= 0, observed: `A=${idA} B=${idB} selected=[${ids}] n=${s.n} (${ms} ms)` };
  });
  add("sel.ctrl-subtractive", "selection", "Ctrl+click entity B added before", "B (and what it added) removed from the selection, A kept", { 2: [34], 3: [29] }, async x => {
    await x.toSummary(); await x.pickAt(a.nodeA); const idA = (await x.selIds())[0]; await x.hoverClick(...a.nodeB.at, { mod: "Shift" });
    await x.until(async () => (await x.selIds()).length >= 2, 10000, 40); const before = await x.selIds();
    const ms = await clicked(x, a.nodeB.at, "Control", SEL("lt", "base"), "ctrl+click B", async () => { const i = await x.selIds(); return i.length < before.length && i.includes(idA); });
    return { pass: ms >= 0 && before.length >= 2, observed: `before=[${before}] after=[${await x.selIds()}] (${ms} ms); expected fewer entities, A kept` };
  });
  add("sel.shift-ctrl-invertive", "selection", "Shift+Ctrl+click B twice", "Toggles: B added, then removed", { 2: [35], 3: [29] }, async x => {
    await x.toSummary(); await x.pickAt(a.nodeA); const base = await x.selIds();
    const m1 = await clicked(x, a.nodeB.at, ["Shift", "Control"], SEL("gt", "base"), "toggle B on", async () => (await x.selIds()).length > base.length); const s1 = await x.selIds();
    const m2 = await clicked(x, a.nodeB.at, ["Shift", "Control"], SEL("lt", "base"), "toggle B off", async () => (await x.selIds()).length < s1.length); const s2 = await x.selIds();
    return { pass: m1 >= 0 && m2 >= 0, observed: `base=[${base}] first=[${s1}] second=[${s2}]` };
  });
  add("sel.empty-click", "selection", "Click empty canvas", "Selection cleared, Summary shown", { 2: [41], 3: [30] }, async x => {
    await x.pickAt(a.nodeA);
    const ms = await clicked(x, a.empty, undefined, SEL("summary"), "click empty canvas", async () => (await x.selection()).summary, 10000, 150);
    return { pass: ms >= 0, observed: `summary=${ms >= 0} after ${ms} ms` };
  });
  if (d === 2) {
    for (const [mode, inv, steps] of [["Selective", 36], ["Additive", 37], ["Subtractive", 38], ["Invertive", 39]]) add(`sel.mode-${mode.toLowerCase()}`, "selection", `Utilities Mode radio ${mode}, then click`, mode === "Selective" ? "Click replaces selection" : mode === "Additive" ? "Click adds to selection (2)" : mode === "Subtractive" ? "Click on selected entity removes it (1)" : "Click on selected entity toggles it off, unselected on", { 2: [inv], 3: [] }, async x => {
      await x.util("Direct Select").catch(() => {}); await x.toSummary(); x.lat(await x.radio(mode === "Subtractive" ? "Additive" : mode), "mode switch");
      const count = async n => { await x.until(async () => (await x.selection()).n === n, 25000, 40); return x.selection(); };
      await x.pickAt(a.nodeA);
      if (mode === "Selective") { const r = await x.pickAt(a.nodeB, { differs: true, lat: true }); const s = await x.selection(); return { pass: s.n === 1, observed: `selection=${JSON.stringify(s)} in ${r.effectMs} ms` }; }
      await clicked(x, a.nodeB.at, undefined, SEL("eq", 2), "click B", async () => (await x.selection()).n === 2, 25000); const s = await count(2);
      if (mode === "Additive") return { pass: s.n === 2, observed: `selection=${JSON.stringify(s)}` };
      if (mode === "Subtractive") { x.lat(await x.radio("Subtractive"), "mode switch"); await clicked(x, a.nodeB.at, undefined, SEL("eq", 1), "click B", async () => (await x.selection()).n === 1, 25000); const s1 = await count(1); return { pass: s.n === 2 && s1.n === 1, observed: `Additive A+B -> ${s.n}, Subtractive click B -> ${JSON.stringify(s1)}` }; }
      await clicked(x, a.nodeB.at, undefined, SEL("eq", 1), "click B", async () => (await x.selection()).n === 1, 25000); const s2 = await count(1);
      return { pass: s.n === 2 && s2.n === 1, observed: `toggle on=${s.n} off=${s2.n}` };
    }, { after: x => x.radio("Selective") });
  }
  add("sel.marquee", "selection", "Marquee Select drag", "Entities inside rectangle selected (N SELECTED header with list)", { 2: [23, 43], 3: [24, 28] }, async x => {
    await x.toSummary();
    if (d === 3) {
      await x.drag(...a.marquee, { n: 6, dt: 100, mod: "Shift", fxUp: SEL("gte", 2) });
      const ms = await afterUp(x, "marquee release", async () => (await x.selection()).n >= 2); const s = await x.selection();
      return { pass: ms >= 0 && /selected/i.test(await x.insp()), observed: `Shift+left drag (3D marquee is a host gesture, no Utilities entry): selection=${JSON.stringify(s)} ms=${ms}` };
    }
    await x.utilsOpen();
    if (!(await x.btn("Marquee Select").count())) return { pass: false, observed: "Marquee Select button missing" };
    await x.util("Marquee Select"); const armed = await x.pressedTools(); await x.drag(...a.marquee, { n: 6, dt: 100, fxUp: SEL("gte", 2) });
    const ms = await afterUp(x, "marquee release", async () => (await x.selection()).n >= 2); const s = await x.selection();
    return { pass: ms >= 0 && /selected/i.test(await x.insp()), observed: `armed=[${armed}] radios=[${await x.radioChecked()}] selection=${JSON.stringify(s)} ms=${ms}` };
  });
  add("sel.marquee-tiny", "selection", "Marquee drag of 2 px on entity", "Acts as a click: that entity alone selected", { 2: [42], 3: [24] }, async x => {
    await x.toSummary(); const [px, py] = a.nodeA.at;
    if (d === 3) {
      await x.hover(px, py, 1500); await x.page.keyboard.down("Shift");
      await x.page.mouse.down(); await x.page.mouse.move(px + 2, py + 1, { steps: 2 }); await x.fxArm(SEL("picked")); await x.page.mouse.up(); x.dragUp = Date.now(); await x.page.keyboard.up("Shift");
      const ms = await afterUp(x, "tiny marquee release", async () => (await x.selIds()).length >= 1 && !(await x.selection()).summary, 15000); const ids = await x.selIds();
      return { pass: ms >= 0 && ids.length === 1, observed: `Shift+2 px drag selected=[${ids}] (${ms} ms)` };
    }
    await x.utilsOpen(); if (!(await x.btn("Marquee Select").count())) return SKIP("no Marquee Select");
    await x.util("Marquee Select"); await x.hover(px, py, 1500);
    await x.page.mouse.down(); await x.page.mouse.move(px + 2, py + 1, { steps: 2 }); await x.fxArm(SEL("picked")); await x.page.mouse.up(); x.dragUp = Date.now();
    const ms = await afterUp(x, "tiny marquee release", async () => (await x.selection()).n >= 1);
    const s = await x.selection();
    return { pass: s.n === 1, observed: `selection=${JSON.stringify(s)}` };
  });
  /** 🚫 Lasso Select is N/A by design in 3D: the 3D inventory has no lasso entry; 3D selects by pick and by the Shift+drag marquee (sel.marquee). */
  add("sel.lasso", "selection", "Lasso Select polygon", "Entities inside polygon selected", { 2: [24], 3: [] }, async x => {
    await x.toSummary(); if (!(await x.btn("Lasso Select").count())) { await x.utilsOpen(); }
    if (!(await x.btn("Lasso Select").count())) return SKIP("no Lasso Select button");
    await x.util("Lasso Select"); await x.lasso(a.lasso, { fxUp: SEL("gte", 2) });
    const ms = await afterUp(x, "lasso release", async () => (await x.selection()).n >= 2); const s = await x.selection();
    return { pass: ms >= 0, observed: `selection=${JSON.stringify(s)}` };
  }, { skipIf: d !== 2 });
  /** 🚫 The Pan utility is N/A by design in 3D: the 3D inventory has no Pan entry; 3D pans by gesture, covered by the cam.pan-* rows. */
  add("util.pan", "utilities", "Pan utility, slow drag +150,+100", "Structure shifts collinearly with the drag (|cos| above 0.85, 0.3 to 3 times its length) and returns when dragged back", { 2: [25], 3: [] }, async x => {
    await x.toSummary(); await x.utilsOpen();
    if (!(await x.btn("Pan").count())) return SKIP("no Pan utility");
    await x.util("Pan"); const [ex, ey] = a.empty, v = [150, 100];
    const m = await x.gesture([ex - 100, ey], v, { n: 10, hover: 400 }), r = x.panVerdict(m, v);
    return { pass: r.pass, observed: r.text };
  }, { skipIf: d !== 2, after: async x => { x.needsReload = true; } });
  add("util.wheel-zoom", "utilities", "Mouse wheel over Model, then back", "Structure spread changes by more than 5 percent and returns within 15 percent when the wheel is reversed", { 2: [17], 3: [38] }, async x => {
    await x.toSummary(); await x.stable(); const s0 = await x.structure(); await x.page.mouse.move(...a.wheel);
    const w = await x.wheelZoom(-500), ms = w.ms; if (ms >= 0) x.lat(ms);
    await x.stable(); const s1 = await x.structure(); await x.page.mouse.wheel(0, 500); await x.stable(); const s2 = await x.structure();
    const r1 = zoomEffect(s0, s1), r2 = zoomReturn(s0, s2);
    return { pass: ms >= 0 && s0.n > 50 && Math.abs(r1 - 1) > 0.05 && Math.abs(r2 - 1) < 0.15, observed: `first change after ${ms} ms${w.cam ? ` (in page: draw submitted after ${w.cam.submitMs.toFixed(0)} ms, next frame at ${w.cam.frameMs.toFixed(0)} ms)` : " (image probe)"}; zoom x${r1.toFixed(2)} (${r1 > 1 ? "zoom in" : "zoom out"}) then x${r2.toFixed(2)} of the start after reversing; pixels ${s0.n}/${s1.n}/${s2.n}` };
  }, { interactiveMs: CAMERA_FRAME_BUDGET_MS, after: async x => { if (d === 2) x.needsReload = true; } });
  add("cam.turns", "camera", "Idle, then drag and wheel in Model", "0 guest turns while idle and while the camera moves (the camera commit waits for a pause), 0 again once it has drained; no main-thread task over 50 ms while it moves", { 2: [], 3: [] }, async x => {
    await x.toSummary(); await x.stable(a.modelClip, 8000, 150);
    const quiet = async ms => { let n = -1; const t = Date.now(); while (Date.now() - t < ms) { n = await x.turnsDuring(() => x.page.waitForTimeout(1500)); if (n === 0) break; } return n; };
    const settled = await quiet(30000), idle = await x.turnsDuring(() => x.page.waitForTimeout(3000));
    const [wx, wy] = a.wheel; await x.page.mouse.move(wx, wy); await quiet(15000); await x.camWatch(true);
    const moving = await x.turnsDuring(async () => {
      await x.page.mouse.down({ button: "middle" }); for (let i = 1; i <= 8; i++) await x.page.mouse.move(wx + i * 8, wy + i * 3);
      await x.page.mouse.up({ button: "middle" }); for (let i = 0; i < 3; i++) await x.page.mouse.wheel(0, i % 2 ? 120 : -120);
    });
    const stats = await x.camStats(); await x.camWatch(false);
    const commit = await x.turnsDuring(() => x.page.waitForTimeout(2500)), drained = await quiet(60000);
    return { pass: settled === 0 && idle === 0 && moving === 0 && drained === 0 && stats.appLongest <= CAMERA_LONG_TASK_MS, observed: `turns: idle ${idle} (settled ${settled}), while moving ${moving}, commit after the pause ${commit}, drained ${drained}; longest app script while moving ${stats.appLongest.toFixed(0)} ms (${stats.longTasks} long tasks), frames p95 ${stats.p95.toFixed(0)} max ${stats.max.toFixed(0)} ms` };
  }, { interactiveMs: 60000, after: async x => { if (d === 2) x.needsReload = true; } });

  if (d === 3) {
    const cam = (id, inv, action, expected, button, mod, kind, util) => add(`cam.${id}`, "camera", action, expected, { 2: [], 3: [inv] }, async x => {
      await x.toSummary(); if (util) await x.util(util); const [px, py] = a.empty;
      const c = await x.viewCenter(), v = kind === "pan" ? [120, 80] : util ? [-100, 0] : [120, 0], m = await x.gesture(util ? [c.cx - c.width / 2 + 0.8 * c.width, c.cy - c.height / 2 + 0.15 * c.height] : [px - 100, py + 250], v, { button, mod }), r = kind === "pan" ? x.panVerdict(m, v) : x.orbitVerdict(m);
      return { pass: r.pass, observed: r.text };
    }, { interactiveMs: CAMERA_FRAME_BUDGET_MS });
    cam("orbit-middle", 33, "Middle drag in Model", "Camera orbits: image changes by 500+ pixels and returns when dragged back", "middle", undefined, "orbit");
    cam("orbit-left", 34, "Left drag on ground", "Camera orbits: image changes by 500+ pixels and returns when dragged back", "left", undefined, "orbit");
    cam("pan-shift-middle", 36, "Shift + middle drag", "Camera pans: structure shifts collinearly with the drag and returns when dragged back", "middle", "Shift", "pan");
    cam("pan-right", 37, "Right drag", "Camera pans: structure shifts collinearly with the drag and returns when dragged back", "right", undefined, "pan");
    cam("orbit-left-transform", 35, "Transform armed, left drag on ground", "Camera orbits: image changes by 500+ pixels and returns when dragged back", "left", undefined, "orbit", "Transform");
    add("cam.set-camera", "camera", "Action Set Camera", "No fem3d control (host gesture): gesture-driven camera change covered by cam.* checks", { 2: [], 3: [123] }, async () => SKIP("host gesture only; covered by cam.orbit-middle, cam.pan-*, util.wheel-zoom"));
    add("view.per-window-state", "windows", "Orbit Model camera, compare Results view", "Results window camera/state independent of Model window", { 2: [], 3: [167] }, async x => {
      await x.toSummary(); await x.canvasLayout(); await x.solved(200000);
      const r0 = await x.stable(a.resultsClip), m0 = await x.stable();
      const c = a.modelClip, sx = Math.round(c.x + c.width * 0.75), sy = c.y + 120;
      const fx = await x.drag(sx, sy, sx + 60, sy + 50, { n: 8, dt: 100, button: "middle", fx: true });
      const m1 = await x.stable(), r1 = await x.stable(a.resultsClip);
      return { pass: fx >= 0 && m0 !== m1 && r0 === r1, observed: `model ${m0}->${m1} (first change after ${fx} ms) results ${r0}->${r1}` };
    }, { fresh: true });
  }

  const gumClip = a.gumClip ?? a.modelClip;
  const gumballBase = async (x, { lat = false } = {}) => {
    await x.toSummary(); const r = await x.pickAt(a.nodeA);
    if (!(await x.pressedTools()).includes("Transform")) { const e = await x.util("Transform"); if (lat) x.lat(e); }
    if (d === 2) await x.until(async () => (await x.analyze(gumClip, "r>200&&g<90&&b<90")).n > 15, 30000, 100);
    if (d === 3) { await x.optionsLayout(); await x.stable(gumClip, 8000, 150); }
    return r;
  };
  add("util.transform-gumball", "utilities", "Transform utility with selection", "Gumball drawn at selection, option checkboxes shown", { 2: [26], 3: [8, 15] }, async x => {
    const r = await gumballBase(x, { lat: true });
    const opts = ["Move", "Rotate", "Scale Axes", "Uniform Scale", ...(d === 3 ? ["Move Planes"] : [])];
    const seen = []; for (const o of opts) if (await x.page.getByRole("checkbox", { name: o, exact: true }).count()) seen.push(o);
    const dr = await x.analyze(gumClip, "r>200&&g<90&&b<90");
    return { pass: r.ok && seen.length === opts.length && dr.n > 15, observed: `pick=${r.ok} options=[${seen}] redPixels=${dr.n}` };
  }, { fresh: d === 3 });
  const OPTS = d === 3 ? [["Move", 9], ["Move Planes", 10], ["Rotate", 11], ["Scale Axes", 12], ["Uniform Scale", 13]] : [["Move", 30], ["Rotate", 30], ["Scale Axes", 30], ["Uniform Scale", 30]];
  for (const [o, n] of OPTS) add(`util.option-${o.toLowerCase().replace(/ /g, "-")}`, "utilities", `Uncheck Transform option ${o}`, "aria-checked false, handle group hidden (image changes), restored when re-checked", { 2: [30], 3: [n] }, async x => {
    await gumballBase(x);
    const box = x.page.getByRole("checkbox", { name: o, exact: true }).first();
    if (!(await box.count())) return { pass: false, observed: `checkbox ${o} missing` };
    if (d === 2) {
      const G = "(r>200&&g<90&&b<90)||(r>230&&g>120&&g<190&&b<70)||(r<110&&g>170&&b>150&&b<230)", n = async () => (await x.analyze(gumClip, G)).n, settle = async want => x.until(async () => want(await n()), 20000, 60);
      const n0 = await n(); const pr = await x.effect({ drew: true }, () => x.tap(box), { wait: 20000, verify: () => settle(v => v < n0 - 15) }), ms = pr.v; if (ms >= 0) x.record(pr, `uncheck ${o}`, pr.harnessMs); const nOff = await n(); const off = !(await x.isOn(box));
      await x.tap(box); await settle(v => Math.abs(v - n0) <= 15); const nOn = await n(); const on = await x.isOn(box);
      return { pass: off && on && nOff < n0 - 15 && Math.abs(nOn - n0) <= 15, observed: `unchecked=${off} gumball pixels ${n0} -> ${nOff} rechecked=${on} -> ${nOn}` };
    }
    await box.hover().catch(() => {}); const h0 = await x.stable(gumClip); const pr = await x.effect({ drew: true }, () => x.tap(box), { wait: 15000, verify: () => x.changed(h0, null, 15000, gumClip) }), c1 = pr.v; if (c1 >= 0) x.record(pr, `uncheck ${o}`, pr.harnessMs);
    const off = !(await x.isOn(box)); const h1 = await x.stable(gumClip);
    await x.tap(box); await x.changed(h1, null, 15000, gumClip); const on = await x.isOn(box); const h2 = await x.stable(gumClip);
    return { pass: off && on && h0 !== h1 && h0 === h2, observed: `unchecked=${off} imageChanged=${h0 !== h1} rechecked=${on} imageRestored=${h0 === h2}` };
  });

  const nHist = async x => (await x.commands()).length;
  const gumballDrag = async (x, option, how, dx, dy = 0, mod) => {
    await x.panel("History", false); await x.panel("Inspection", true);
    const all = d === 3 ? ["Move", "Move Planes", "Rotate", "Scale Axes", "Uniform Scale"] : ["Move", "Rotate", "Scale Axes", "Uniform Scale"];
    const hh = await x.handleOf(option, gumClip);
    if (!hh) return { pass: false, observed: `no gumball handle found for ${option} (diff of image with option on/off empty)` };
    await x.soloOption(option, all);
    const p = hh[how] ?? [hh.cx, hh.cy]; const gx = hh.clip.x + p[0], gy = hh.clip.y + p[1];
    const h0 = await x.hash(gumClip); const n0 = await nHist(x); await x.panel("History", false);
    const mark = x.mark();
    const fxMs = await x.drag(gx, gy, gx + dx, gy + dy, { n: 12, dt: 100, hover: 1200, fx: gumClip });
    const n1 = await (async () => { const ms = await x.until(async () => (await nHist(x)) > n0, 60000, 200); let last = -1; await x.until(async () => { const n = await nHist(x); const quiet = n === last; last = n; return quiet; }, 12000, 300); return { ms, n: await nHist(x) }; })();
    await x.panel("History", false); await x.panel("Inspection", true);
    const h1 = await x.hash(gumClip); const con = x.consoleSince(mark);
    return { pass: n1.n > n0 && h0 !== h1 && fxMs >= 0 && con.fatal === 0, observed: `handle@${Math.round(gx)},${Math.round(gy)} first image change after ${fxMs} ms commands ${n0}->${n1.n} imageChanged=${h0 !== h1} fatal=${con.fatal} ${con.fatalFirst.join("|")}`, gx, gy, h0 };
  };
  add("gumball.translate", "utilities", "Drag move handle +60 px", "Entity moves, History gains a command, Results re-solve", { 2: [27], 3: [16] }, async x => {
    await gumballBase(x); const r = await gumballDrag(x, "Move", "right", 60); r.observed += ` solved=${await x.solved(150000)}`; return r;
  }, { timeout: 300000, fresh: true });
  add("gumball.guide-cleared", "utilities", "View after translate drag", "No leftover guide line across the viewport", { 2: [], 3: [23] }, async x => {
    const t = await x.analyze(gumClip, "r>200&&g<110&&b<90"); const l = t.run;
    return { pass: l < 250, observed: `longest red/orange horizontal run=${l}px` };
  });
  add("gumball.undo-step", "utilities", "Ctrl+Z after the gumball drag", "Gesture reverted in one undo step", { 2: [], 3: [22] }, async x => {
    let n0 = await nHist(x), quiet = 0;
    await x.until(async () => { const n = await nHist(x); quiet = n === n0 ? quiet + 1 : 0; n0 = n; return quiet >= 4; }, 90000, 300);
    await x.panel("History", false); await x.panel("Inspection", true); await x.stable(gumClip, 6000, 150);
    const h0 = await x.hash(gumClip); await x.page.mouse.move(...a.wheel); const pr = await x.effect({ drew: true }, () => x.page.keyboard.press("Control+z"), { wait: 20000, verify: () => x.changed(h0, null, 20000, gumClip) });
    const vis = pr.v; if (vis >= 0) x.record(pr, "undo (Ctrl+Z)", pr.harnessMs);
    const ms = await x.until(async () => (await nHist(x)) !== n0, 60000, 200);
    return { pass: ms >= 0 && vis >= 0, observed: `commands ${n0} -> ${await nHist(x)} (${ms} ms); image reverted after ${vis} ms` };
  });
  add("gumball.plane", "utilities", "Drag plane handle (Move Planes)", "Geometry moves on the plane", { 2: [], 3: [17] }, async x => {
    await gumballBase(x); return gumballDrag(x, "Move Planes", "quad", 40, -30);
  }, { skipIf: d !== 3, timeout: 300000, fresh: true });
  const dist = (p, q) => Math.hypot(...p.map((v, i) => v - q[i]));
  const mid = (p, q) => p.map((v, i) => (v + q[i]) / 2);
  const readTree = async x => {
    await x.panel("Artifact", true); await x.treeSettled();
    const r = { p: await x.nodePositions(), h: await x.treeHeadCounts() };
    await x.ensureInsp(); await x.layoutSettled(); return r;
  };
  const gumballGeometry = async (x, option, how, dx, kind) => {
    await x.toSummary(); const c0 = await x.counts(); const t0 = await readTree(x); const heads0 = t0.h;
    const pair = await x.pickPair(a.nodeA, a.nodeB); if (!pair.ok) return { pass: false, observed: `precondition: two nodes not selected ${JSON.stringify(pair)}` };
    if (!(await x.pressedTools()).includes("Transform")) await x.util("Transform");
    if (d === 2) await x.until(async () => (await x.analyze(gumClip, "r>200&&g<90&&b<90")).n > 15, 30000, 100);
    if (d === 3) { await x.optionsLayout(); await x.stable(gumClip, 8000, 150); }
    const p0 = t0.p;
    const r = await gumballDrag(x, option, how, dx); if (r.pass === false && !/commands/.test(r.observed)) return r;
    const known = Object.keys(p0).length >= 2;
    let p1 = p0, settled = false, last = "";
    const moved = () => Object.keys(p0).filter(k => p1[k] && dist(p0[k], p1[k]) > 1e-6);
    if (known) await x.until(async () => { p1 = (await readTree(x)).p; const key = JSON.stringify(p1); settled = moved().length > 0 && key === last; last = key; return settled; }, 90000, 500);
    const s = await x.solved(240000); const heads1 = (await readTree(x)).h; await x.toSummary(); const c1 = await x.counts();
    const con = x.consoleSince(x.mark?.() ?? 0);
    const same = Object.keys(heads0).length > 0 && JSON.stringify(heads0) === JSON.stringify(heads1) && (!c0 || !c1 || sum(c0) === sum(c1));
    let geo = true, why = "";
    if (known) {
      const M = moved(); const c = pts => pts[0].map((_, i) => pts.reduce((a, q) => a + q[i], 0) / pts.length);
      const A0 = M.map(k => p0[k]), A1 = M.map(k => p1[k]); const cen = M.length ? dist(c(A0), c(A1)) : Infinity;
      const keysSame = Object.keys(p0).length === Object.keys(p1).length;
      const rat = []; for (let i = 0; i < M.length; i++) for (let j = i + 1; j < M.length; j++) { const d0 = dist(A0[i], A0[j]); if (d0 > 1e-6) rat.push(dist(A1[i], A1[j]) / d0); }
      const lo = Math.min(...rat), hi = Math.max(...rat), tol = 0.01;
      if (kind === "rotate") { geo = settled && M.length >= 2 && keysSame && cen < 0.03 && lo > 1 - tol && hi < 1 + tol; why = `moved ${M.length} nodes [${M}] centroidShift=${cen.toFixed(3)} distance ratios ${lo.toFixed(4)}..${hi.toFixed(4)} nodes ${Object.keys(p0).length}->${Object.keys(p1).length}`; }
      else if (kind === "axis") { geo = settled && M.length >= 2 && keysSame && cen < 0.03 && (Math.abs(lo - 1) > 0.01 || Math.abs(hi - 1) > 0.01); why = `moved ${M.length} nodes [${M}] centroidShift=${cen.toFixed(3)} axis factors ${lo.toFixed(3)}..${hi.toFixed(3)}`; }
      else { geo = settled && M.length >= 2 && keysSame && cen < 0.03 && hi - lo < tol && Math.abs(lo - 1) > 0.01; why = `moved ${M.length} nodes [${M}] centroidShift=${cen.toFixed(3)} uniform factor ${lo.toFixed(3)}..${hi.toFixed(3)}`; }
    } else why = "tree gave no node coordinates";
    known || (geo = false);
    return { pass: r.h0 !== undefined && same && geo && s >= 0 && con.fatal === 0, observed: `${r.observed} ${why} entities ${JSON.stringify(heads0)}->${JSON.stringify(heads1)} summary ${c0 ? sum(c0) : "?"}->${c1 ? sum(c1) : "?"} solved=${s}` };
  };
  add("gumball.rotate-small", "utilities", "Select two nodes, drag rotate ring about 18 px", "Selection rotates about its centroid (distance and centroid kept, others fixed), entity counts unchanged, Results re-solve", { 2: [28], 3: [18] }, async x => gumballGeometry(x, "Rotate", "bottom", 18, "rotate"), { timeout: 700000, fresh: true });
  add("gumball.rotate-large", "utilities", "Select two nodes, drag rotate ring about 60 px", "Positions map exactly by a rotation, every entity stays in the model (counts unchanged), no analysis failure", { 2: [28], 3: [19] }, async x => {
    const r = await gumballGeometry(x, "Rotate", "bottom", 60, "rotate"); return { pass: r.pass && !/failed/i.test(await x.caption()), observed: `${r.observed} caption=${JSON.stringify(await x.caption())}` };
  }, { timeout: 700000, fresh: true });
  add("gumball.scale-axis", "utilities", "Select two nodes, drag axis scale cube", "Selection scales along the axis about its centroid (centroid kept, spacing changes), others fixed", { 2: [29], 3: [20] }, async x => gumballGeometry(x, "Scale Axes", "right", 40, "axis"), { timeout: 700000, fresh: true });
  add("gumball.scale-uniform", "utilities", "Select two nodes, drag uniform scale handle", "Selection scales uniformly about its centroid (direction and centroid kept, spacing changes), others fixed", { 2: [29], 3: [21] }, async x => gumballGeometry(x, "Uniform Scale", "right", 30, "scale"), { timeout: 700000, fresh: true });
  add("gumball.pointer-cancel", "utilities", "Pointer cancel during gumball drag", "Selection kept, no panic", { 2: [31], 3: [] }, async x => {
    await x.toSummary(); const r = await x.pickAt(a.nodeA); await x.util("Transform").catch(() => {});
    const hh = await x.handleOf("Move"); if (!hh) return { pass: false, observed: "no gumball handle" };
    const gx = hh.clip.x + hh.right[0], gy = hh.clip.y + hh.right[1]; const mark = x.mark();
    await x.hover(gx, gy, 1200); await x.page.mouse.down(); await x.page.mouse.move(gx + 20, gy, { steps: 5 });
    await x.page.evaluate(() => { const c = document.querySelector("canvas"); c?.dispatchEvent(new PointerEvent("pointercancel", { bubbles: true, pointerId: 1 })); });
    await x.page.mouse.up(); await x.stable(a.modelClip, 4000, 150); const s = await x.selection(); const con = x.consoleSince(mark);
    return { pass: r.ok && s.n >= 1 && con.fatal === 0, observed: `selection=${JSON.stringify(s)} fatal=${con.fatal}` };
  }, { skipIf: d !== 2 });
  const entityPoint = async (x, reselect) => {
    const cl = a.modelClip, park = () => x.page.mouse.move(20, 500);
    await park(); await x.stable(cl, 3000, 100); const on = await b64(x, cl);
    if (d === 3) {
      await x.tap(x.btn("Transform").first()); await x.stable(cl, 3000, 100); await park(); const off = await b64(x, cl);
      await x.util("Transform"); await x.stable(cl, 3000, 100); await park();
      const diff = await x.diffShots(on, off, cl.height - 130);
      return { on, pt: diff.n >= 40 ? [cl.x + diff.cx, cl.y + diff.cy, diff.n] : null };
    }
    await x.runAction("clearSelection", {}, { verify: { pre: async () => 0, post: async () => (await x.selection()).summary }, timeout: 20000 });
    await x.canvasLayout(); await park(); await x.stable(cl, 3000, 100); const off = await b64(x, cl);
    await reselect(); await park();
    const diff = await x.diffShots(on, off);
    return { on, pt: diff.n >= 8 ? [cl.x + diff.cx, cl.y + diff.cy, diff.n] : null };
  };
  const focusCheck = (id, action, group, row, inv) => add(id, "inspection", action, "Camera recentres on the entity: its highlight ends within 12 percent of the view size from the view centre, after the view had been displaced", inv, async x => {
    const reselect = () => x.selectRow(a.rows[row], { group });
    await x.panel("Inspection", true); const r = await reselect();
    if (!r.ok) return { pass: false, observed: `precondition: ${r.why ?? "row not selectable"}` };
    if (d === 3) { await x.util("Transform"); await x.panel("Inspection", true); await reselect(); }
    const btn = x.inspTree().getByRole("button", { name: "Focus", exact: true }).first();
    if (!(await btn.count())) return { pass: false, observed: `no Focus button on the ${row} inspection; inventory F39 lists Focus for it` };
    const c = await x.viewCenter(), tol = 0.12 * Math.min(c.width, c.height), cl = a.modelClip;
    await x.page.mouse.move(cl.x + 20, cl.y + 60); await x.page.mouse.wheel(0, -700); await x.stable(cl, 6000, 150);
    let e0 = await entityPoint(x, reselect); await x.ensureInsp();
    if (!e0.pt && d === 3) { await x.page.mouse.move(cl.x + 20, cl.y + 60); await x.page.mouse.wheel(0, 450); await x.stable(cl, 6000, 150); e0 = await entityPoint(x, reselect); await x.ensureInsp(); }
    const p0 = e0.pt, h0 = await x.hash(cl); const pr = await x.effect({ drew: true }, () => btn.click({ timeout: 6000 }), { wait: 8000, verify: () => x.changed(h0, null, 8000, cl) });
    const ms = pr.v; if (ms >= 0) x.record(pr, "Focus button", pr.harnessMs);
    await x.stable(cl, 6000, 150); const e1 = await entityPoint(x, reselect);
    const p1 = e1.pt, how = d === 3 ? "Transform gumball at the selection pivot" : "selection highlight";
    const d0 = p0 ? dist2(p0, [c.cx, c.cy]) : Infinity, d1 = p1 ? dist2(p1, [c.cx, c.cy]) : null;
    const seen = `view centre (${Math.round(c.cx)},${Math.round(c.cy)}) tolerance ${Math.round(tol)} px; before Focus ${p0 ? `entity at (${Math.round(p0[0])},${Math.round(p0[1])}), ${Math.round(d0)} px away` : "entity highlight off-screen or undetectable"}; image changed after ${ms} ms; after Focus ${p1 ? `entity at (${Math.round(p1[0])},${Math.round(p1[1])}), ${Math.round(d1)} px away (${how})` : "highlight not detectable"}`;
    if (!p1) return ms >= 0 ? SKIP(`selection highlight of ${row} not measurable; ${seen}`) : { pass: false, observed: `Focus changed nothing; ${seen}` };
    return { pass: r.ok && ms >= 0 && d1 <= tol && d0 > d1 + 10, observed: seen };
  }, { fresh: true, timeout: 300000, after: async x => { x.needsReload = true; } });
  focusCheck("focus.entity", "Inspection Focus on node", "Nodes", "node", { 2: [55], 3: [39] });
  focusCheck("focus.element", "Inspection Focus on element", "Elements", "element", { 2: [55], 3: [40] });
  focusCheck(d === 2 ? "focus.region" : "focus.solid", d === 2 ? "Inspection Focus on region" : "Inspection Focus on solid", d === 2 ? "Regions" : "Solids", d === 2 ? "region" : "solid", { 2: [55], 3: [40] });
  focusCheck("focus.support", "Inspection Focus on support", "Supports", "support", { 2: [55], 3: [40] });
  focusCheck("focus.load", "Inspection Focus on nodal load", "Load Cases", "loadNodal", { 2: [55], 3: [40] });

  const nodeIdsOf = async (x, n) => {
    await x.panel("Artifact", true); await x.expandGroup("Nodes"); const ids = [];
    for (const dy of [-9000, ...Array(60).fill(500)]) {
      await x.scrollTree(dy); const before = ids.length;
      for (const k of Object.keys(await x.nodePositions())) if (!ids.includes(k)) ids.push(k);
      if (ids.length >= n || (dy > 0 && ids.length === before && ids.length > 0)) break;
    }
    return ids;
  };
  add("inspect.select-cap", "inspection", "House: open the node reference (element Start or support Node) and pick the last node", "The reference is a windowed picker (more than 32 targets) that reaches every node by scrolling and the last node can be chosen; the document keeps it", { 2: [], 3: [57, 59] }, async x => {
    const sw = await switchExample(x, "House"); if (!sw.ok) return { pass: false, observed: `precondition: House did not load (${sw.missing ? `options ${sw.options}` : `installed ${sw.effect} ms solved ${sw.solved}`})` };
    await x.panel("Artifact", true); const n = await x.groupCount("Nodes");
    if (n === null || n <= 32) return { pass: false, observed: `precondition: House has ${n} nodes, the picker needs more than 32` };
    const nodes = await nodeIdsOf(x, n), last = nodes[nodes.length - 1]; let owner = null;
    for (const [group, label, keys] of [["Elements", "Start", ["element.start"]], ["Supports", "Node", ["support.node", "support.node-id"]]]) { const ids = await x.entityIds(group); if (ids.length) { owner = { group, label, keys, id: ids[0] }; break; } }
    if (!owner || !last) return { pass: false, observed: `precondition: ${nodes.length} node ids, no element or support row with a node select in the House tree` };
    const row = new RegExp("^" + esc(owner.id) + "\\b"), sel = await x.selectRow(row, { group: owner.group }); if (!sel.ok) return { pass: false, observed: `precondition: ${owner.group} row ${owner.id} not selectable` };
    const insp = x.inspTree(), picker = insp.getByRole("treeitem", { name: new RegExp("^" + esc(owner.label) + "(?: |$)") }).first();
    if (!(await picker.count())) return { pass: false, observed: `${owner.label} picker missing on ${owner.group} ${owner.id}; inspection="${(await x.insp()).slice(0, 160)}"` };
    const optionIds = async () => insp.locator('[id*=".option."]').evaluateAll(es => es.map(e => e.id.split(".option.").pop()));
    const t = Date.now(); await x.tap(picker); const opened = await x.until(async () => (await optionIds()).length > 0, 8000, 40); if (opened >= 0) x.lat(Date.now() - t);
    const seen = new Set(); let still = 0, rounds = 0;
    while (opened >= 0 && still < 4 && rounds++ < 120) {
      const before = seen.size; for (const id of await optionIds()) seen.add(id);
      still = seen.size === before ? still + 1 : 0; if (nodes.every(id => seen.has(id))) break;
      await insp.locator('[id*=".option."]').last().scrollIntoViewIfNeeded().catch(() => {}); await x.page.waitForTimeout(120);
    }
    const missing = nodes.filter(id => !seen.has(id));
    if (opened < 0 || missing.length) return { pass: false, observed: `${n} nodes, picker opened=${opened >= 0}; reached ${seen.size} options in ${rounds} scroll rounds; unreachable: ${missing.slice(0, 8).join(",")}${missing.length > 8 ? ` +${missing.length - 8}` : ""}` };
    const option = insp.locator(`[id$=".option.${last}"]`).first(); await option.scrollIntoViewIfNeeded(); const tp = Date.now(); await option.click({ timeout: 8000 });
    const shows = async () => (((await picker.innerText().catch(() => "")) ?? "").includes(last));
    const applied = await x.until(shows, 30000, 60); if (applied >= 0) x.lat(Date.now() - tp);
    const other = (await x.entityIds(owner.group)).find(id => id !== owner.id);
    if (other) await x.selectRow(new RegExp("^" + esc(other) + "(?: |$)"), { group: owner.group });
    const back = await x.selectRow(row, { group: owner.group }), kept = back.ok && (await x.until(async () => (await insp.getByRole("treeitem", { name: new RegExp("^" + esc(owner.label) + "(?: |$)") }).first().innerText().catch(() => "")).includes(last), 15000, 80)) >= 0;
    return { pass: applied >= 0 && kept, effectMs: applied >= 0 ? applied : undefined, observed: `${n} nodes, picker opened after ${opened} ms, reached all ${seen.size} options by scrolling (${rounds} rounds); picked #${nodes.length} "${last}": row shows it after ${applied} ms, kept after reselect=${kept}` };
  }, { skipIf: d !== 3, slow: true, fresh: true, timeout: 900000, interactiveMs: 1500, after: async x => { x.needsReload = true; } });

  const cnt = async x => { const c = await x.counts(); return c; };
  const delDef = (id, action, expected, inv, how) => add(id, "delete", action, expected, inv, async x => {
    const c0 = await cnt(x); if (!c0) return { pass: false, observed: "no summary counts" };
    const mark = x.mark(); x.tAct = 0; x.delSpec = { metric: { name: "summarySum", op: "lt", n: sum(c0) } }; const picked = await how(x); if (picked && picked.ok === false) return { pass: false, observed: `precondition: ${JSON.stringify(picked)}` };
    const gone = () => x.until(async () => { const k = await x.summaryCounts(); return Object.keys(k).length && sum(k) < sum(c0); }, 40000, 50);
    const dl = x.tAct ? await x.fxAfter(gone, { wait: 20000 }) : { v: await gone(), probe: null }; await x.fxOff(); const ms = dl.v;
    if (ms >= 0 && x.tAct) x.record(dl.probe, "delete", dl.harnessMs);
    const c1 = await x.counts(); const con = x.consoleSince(mark);
    return { pass: !!c1 && sum(c1) < sum(c0) && con.fatal === 0, observed: `entities ${sum(c0)} -> ${c1 ? sum(c1) : "?"} (${ms} ms) fatal=${con.fatal}` };
  }, { timeout: 120000, fresh: true });
  add("del.reference", "delete", "Fresh baseline", "Demo counts captured", { 2: [], 3: [] }, async x => ({ pass: !!(await cnt(x)), observed: JSON.stringify(await x.counts()) }), { fresh: true });
  delDef("del.key-canvas", "Canvas pick then Delete key", "Entity removed", { 2: [47], 3: [42] }, async x => { const r = await x.pickAt(a.nodeA); await x.page.mouse.move(...a.nodeA.at); x.tAct = Date.now(); await x.fxArm(x.delSpec); await x.page.keyboard.press("Delete"); return r; });
  const nodesNow = async x => { await x.panel("Artifact", true); return x.groupCount("Nodes"); };

  const keyHist = async (x, keys) => {
    await x.panel("Artifact", true); const g0 = await x.groupCount("Nodes");
    const ad = await x.runAction("addNode", { x: 3.5, y: 3.5, z: 0 }, { measure: false, verify: { pre: async () => g0, post: async p => (await x.groupCount("Nodes")) === p + 1 } });
    if (!ad.pass) return { pass: false, observed: `precondition addNode failed: ${ad.observed}` };
    await x.page.evaluate(() => document.activeElement?.blur?.()); await x.hover(...a.wheel, 400);
    const seen = [];
    for (const [key, want] of keys) {
      await x.fxArm({ metric: { name: "groupCount", arg: "Nodes", op: "eq", n: g0 + want } }, { from: "key" }); await x.page.keyboard.press(key); const kr = await x.fxAfter(() => x.until(async () => (await nodesNow(x)) === g0 + want, 40000, 50), { wait: 20000 }); await x.fxOff(); const ms = kr.v; if (ms >= 0) x.record(kr.probe, key, kr.harnessMs); seen.push(`${key} -> nodes ${await nodesNow(x)} (want ${g0 + want}, ${ms} ms)`);
      if (ms < 0) return { pass: false, observed: seen.join("; ") };
      await x.page.mouse.move(...a.wheel);
    }
    return { pass: true, observed: `base ${g0}; ${seen.join("; ")}` };
  };
  add("hist.undo-key", "history", "Ctrl+Z after an edit", "The added node is removed", { 2: [112], 3: [45] }, async x => keyHist(x, [["Control+z", 0]]));
  add("hist.redo-shift", "history", "Ctrl+Z then Ctrl+Shift+Z", "Edit re-applied", { 2: [113], 3: [46] }, async x => keyHist(x, [["Control+z", 0], ["Control+Shift+z", 1]]));
  add("hist.redo-y", "history", "Ctrl+Z then Ctrl+Y", "Edit re-applied", { 2: [114], 3: [47] }, async x => keyHist(x, [["Control+z", 0], ["Control+y", 1]]));
  const histEdit = async x => {
    await x.panel("Artifact", true); const g0 = await x.groupCount("Nodes");
    const ad = await x.runAction("addNode", { x: 2.5, y: 2.5, z: 0 }, { measure: false, verify: { pre: async () => g0, post: async p => (await x.groupCount("Nodes")) === p + 1 } });
    return { ad, g0 };
  };
  add("hist.buttons", "history", "History panel Undo then Redo buttons", "Undo removes the node just added, Redo restores it", { 2: [115, 116], 3: [48] }, async x => {
    const { ad, g0 } = await histEdit(x); if (!ad.pass) return { pass: false, observed: `precondition addNode failed: ${ad.observed}` };
    await x.panel("History", true);
    const press = async (n, want) => { const b = x.historyPanel().getByRole("button", { name: n, exact: true }).first(); await x.fxArm({ metric: { name: "groupCount", arg: "Nodes", op: "eq", n: want } }); await b.click({ timeout: 8000 }); };
    const nodes = async () => { const v = await x.groupCount("Nodes"); await x.panel("History", true); return v; };
    await press("Undo", g0); const ur = await x.fxAfter(() => x.until(async () => (await nodes()) === g0, 30000, 50), { wait: 20000 }); await x.fxOff(); const um = ur.v; if (um >= 0) x.record(ur.probe, "Undo button", ur.harnessMs); const u = await nodes();
    await press("Redo", g0 + 1); const rr = await x.fxAfter(() => x.until(async () => (await nodes()) === g0 + 1, 30000, 50), { wait: 20000 }); await x.fxOff(); const rm = rr.v; if (rm >= 0) x.record(rr.probe, "Redo button", rr.harnessMs); const r = await nodes();
    return { pass: um >= 0 && rm >= 0, observed: `nodes base ${g0} after edit ${g0 + 1} after Undo ${u} (${um} ms) after Redo ${r} (${rm} ms)` };
  });
  add("hist.command-log", "history", "History Commands list after edits", "Rows listed for the executed edits", { 2: [8], 3: [54] }, async x => {
    const { ad } = await histEdit(x); if (!ad.pass) return { pass: false, observed: `precondition addNode failed: ${ad.observed}` };
    let c = []; await x.until(async () => { c = await x.commands(); return c.some(r => /Create node/i.test(r)); }, 20000, 150);
    return { pass: c.some(r => /Create node/i.test(r)), observed: `${c.length} rows: ${c.slice(0, 5).join(" | ")}` };
  });
  add("hist.palette-undo-redo", "history", "Palette Undo and Redo", "Edit reverted and re-applied", { 2: [115, 116], 3: [121] }, async x => {
    await x.toSummary(); const base = sum(await x.summaryCounts()); const g = await x.groupCount("Nodes");
    const ad = await x.runAction("addNode", { x: 1.5, y: 1.5, z: 0 }, { measure: false, verify: { pre: async () => x.groupCount("Nodes"), post: async p => (await x.groupCount("Nodes")) === p + 1 } });
    const NODES = n => ({ metric: { name: "groupCount", arg: "Nodes", op: "eq", n } });
    const un = await x.runAction("undo", {}, { verify: { fx: NODES(g), pre: async () => 0, post: async () => (await x.groupCount("Nodes")) === g } });
    const re = await x.runAction("redo", {}, { verify: { fx: NODES(g + 1), pre: async () => 0, post: async () => (await x.groupCount("Nodes")) === g + 1 } });
    return { pass: ad.pass && un.pass && re.pass, observed: `add:${ad.pass} undo:${un.pass} redo:${re.pass} base=${base}` };
  }, { timeout: 330000 });
  delDef("del.key-tree", "Tree row select then Delete key", "Entity removed", { 2: [48], 3: [42] }, async x => { const r = await x.selectRow(a.rows.element2, { group: "Elements" }); await x.page.evaluate(() => document.activeElement?.blur?.()); await x.hover(...a.wheel, 400); x.tAct = Date.now(); await x.fxArm(x.delSpec); await x.page.keyboard.press("Delete"); return r; });
  delDef("del.backspace-tree", "Tree row select then Backspace", "Entity removed", { 2: [49], 3: [43] }, async x => { const r = await x.selectRow(a.rows.element, { group: "Elements" }); await x.page.evaluate(() => document.activeElement?.blur?.()); await x.hover(...a.wheel, 400); x.tAct = Date.now(); await x.fxArm(x.delSpec); await x.page.keyboard.press("Backspace"); return r; });
  delDef("del.backspace-canvas", "Canvas pick then Backspace", "Entity removed", { 2: [50], 3: [43] }, async x => { const r = await x.pickAt(a.nodeB); await x.page.mouse.move(...a.nodeB.at); x.tAct = Date.now(); await x.fxArm(x.delSpec); await x.page.keyboard.press("Backspace"); return r; });
  delDef("del.inspection-element", "Inspection Delete on element", "Element removed", { 2: [51], 3: [44] }, async x => { const r = await x.selectRow(a.rows.element3 ?? a.rows.element2, { group: "Elements" }); if (r.ok === false) return r; x.tAct = Date.now(); await x.fxArm(x.delSpec); await x.btn("Delete").last().click({ timeout: 6000 }); return r; });
  delDef("del.inspection-node", "Inspection Delete on node", "Node and dependents removed", { 2: [52], 3: [] }, async x => { const r = await x.selectRow(a.rows.node2, { group: "Nodes" }); if (r.ok === false) return r; x.tAct = Date.now(); await x.fxArm(x.delSpec); await x.btn("Delete").last().click({ timeout: 6000 }); return r; });
  const ENT = d === 2 ? [["support", "Supports"], ["loadNodal", "Load Cases"], ["region", "Regions"], ["combination", "Combinations"], ["loadCase", "Load Cases"], ["section", "Sections"], ["material", "Materials"]] : [["support", "Supports"], ["loadNodal", "Load Cases"], ["solid", "Solids"], ["combination", "Combinations"], ["loadCase", "Load Cases"], ["section", "Sections"], ["material", "Materials"]];
  const REFUSAL = { material: [/Nothing was removed: the material .* is still used by/, /Nichts wurde entfernt: Das Material .* wird noch von/], section: [/Nothing was removed: the section .* is still used by/, /Nichts wurde entfernt: Der Querschnitt .* wird noch von/], loadCase: [/Nothing was removed: the load case .* is still used by the combinations/, /Nichts wurde entfernt: Der Lastfall .* wird noch von den Kombinationen/] };
  for (const [k, g] of ENT) {
    if (REFUSAL[k]) add(`del.inspection-${k}`, "delete", `Inspection Delete on a referenced ${k}`, `Refused with an accessible EN notice naming the referrers; nothing removed`, { 2: [53], 3: [] }, async x => {
      const c0 = await cnt(x); if (!c0) return { pass: false, observed: "no summary counts" };
      const mark = x.mark(); const r = await x.selectRow(a.rows[k], { group: g }); if (r.ok === false) return { pass: false, observed: `precondition: ${JSON.stringify(r)}` };
      await x.fxArm({ appears: REFUSAL[k][0].source }); await x.btn("Delete").last().click({ timeout: 6000 }); let notice = null; const nr = await x.fxAfter(async () => { notice = await x.waitAlert(REFUSAL[k][0], 20000); return notice ? 0 : -1; }, { wait: 20000 }); await x.fxOff(); if (notice) x.record(nr.probe, "refusal notice", nr.harnessMs); const c1 = await x.counts(); const con = x.consoleSince(mark);
      return { pass: !!notice && !!c1 && sum(c1) === sum(c0) && con.fatal === 0, observed: `notice=${JSON.stringify(notice)} entities ${sum(c0)} -> ${c1 ? sum(c1) : "?"} fatal=${con.fatal}` };
    }, { timeout: 120000, fresh: true });
    else if (k === "loadNodal") add(`del.inspection-${k}`, "delete", "Inspection Delete on a nodal load", "The load row leaves its load case (the case count is unchanged)", { 2: [53], 3: [] }, async x => {
      const mark = x.mark(); const r = await x.selectRow(a.rows[k], { group: g }); if (r.ok === false) return { pass: false, observed: `precondition: ${JSON.stringify(r)}` };
      const rows = () => x.rowLoc(a.rows[k]).count(); const n0 = await rows();
      await x.fxArm({ metric: { name: "rows", arg: { sel: "[role=tree] [role=treeitem],[role=tree] [role=button]", re: a.rows[k].source }, op: "lt", n: "base" } }); await x.btn("Delete").last().click({ timeout: 6000 }); const lr = await x.fxAfter(() => x.until(async () => (await rows()) < n0, 40000, 50), { wait: 20000 }); await x.fxOff(); const ms = lr.v; if (ms >= 0) x.record(lr.probe, "delete load row", lr.harnessMs); const con = x.consoleSince(mark);
      return { pass: ms >= 0 && con.fatal === 0, observed: `load rows ${n0} -> ${await rows()} (${ms} ms) fatal=${con.fatal}` };
    }, { timeout: 120000, fresh: true });
    else delDef(`del.inspection-${k}`, `Inspection Delete on ${k}`, `${k} removed`, { 2: [53], 3: [] }, async x => { const r = await x.selectRow(k === "support" ? a.rows.supportB ?? a.rows.support : a.rows[k], { group: g }); if (r.ok === false) return r; x.tAct = Date.now(); await x.fxArm(x.delSpec); await x.btn("Delete").last().click({ timeout: 6000 }); return r; });
  }
  add("del.palette-remove-selection", "delete", "Palette Remove Selection with element selected", "Selection removed (count drops)", { 2: [105], 3: [109] }, async x => {
    await x.selectRow(a.rows.element2, { group: "Elements" }); const g = await x.groupCount("Elements");
    const r = await x.runAction("removeSelection", {}, { verify: { fx: { metric: { name: "groupCount", arg: "Elements", op: "lt", n: g } }, pre: async () => 0, post: async () => (await x.groupCount("Elements")) < g } });
    return r;
  }, { timeout: 120000, fresh: true });
  add("del.combination-term-zero", "delete", "Combination term factor 0", "The term leaves the Inspection and the other term stays", { 2: [54], 3: [93] }, async x => {
    await x.selectRow(a.rows.combination, { group: "Combinations" });
    const f = await x.field(/dead/i, ["combination.term.dead"]); if (!f) return { pass: false, observed: "no term factor field" };
    const inputs = () => x.inspTree().locator("input").count(); const n0 = await inputs(); x.fxEdit = { spec: { metric: { name: "count", arg: '[id="framework.panelTab.framework.panel.inspection"] input', op: "lt", n: "base" } }, armed: false }; await x.setField(f, 0); x.fxEdit = null;
    const tr = await x.fxAfter(() => x.until(async () => (await inputs()) === n0 - 1 && !(await x.field(/dead/i, ["combination.term.dead"])), 30000, 50), { wait: 20000 }); await x.fxOff(); const ms = tr.v; if (ms >= 0) x.record(tr.probe, "term factor 0", tr.harnessMs);
    return { pass: ms >= 0 && (await x.field(/live/i, ["combination.term.live"])) !== null, observed: `inputs ${n0} -> ${await inputs()}, term removed after ${ms} ms` };
  }, { fresh: true });

  const ckp = (id, action, expected, inv, run, o = {}) => add(id, "history", action, expected, inv, run, { timeout: 120000, ...o });
  const checkoutRow = x => x.page.locator('[id="panel:framework.panel.history/framework.history.checkoutCheckpoint"]').first();
  const checkoutEnabled = async x => { await x.panel("History", true); const row = checkoutRow(x); return (await row.count()) > 0 && (await row.getAttribute("aria-disabled")) !== "true"; };
  const historyText = async x => x.historyPanel().getByRole("tree").filter({ hasText: /Commit Checkpoint/ }).last().innerText().catch(() => "");
  const settle = ms => new Promise(r => setTimeout(r, ms));
  const editOnce = async x => { await x.panel("Artifact", true); const m0 = await x.groupCount("Nodes"); const p = await x.runAction("addNode", { x: 6, y: 6, z: 0 }, { verify: { pre: async () => 0, post: async () => (await x.groupCount("Nodes")) === m0 + 1 }, timeout: 60000 }); await settle(2500); return p; };
  const commitAndWait = async (x, edit = true) => { if (edit) { const p = await editOnce(x); if (!p.pass) return p; } const r = await x.runAction("commitCheckpoint", {}, { verify: { pre: async () => 0, post: () => checkoutEnabled(x) }, timeout: 30000 }); return r; };
  ckp("ckp.commit", "Palette Commit Checkpoint", "Checkpoint created: the Checkout Checkpoint row becomes enabled (or the History list changes if it already was), no error", { 2: [117], 3: [49, 50] }, async x => {
    const p = await editOnce(x); if (!p.pass) return { pass: false, observed: `precondition edit failed: ${p.observed}` };
    await x.panel("History", true); const en0 = await checkoutEnabled(x), t0 = await historyText(x), n0 = await nHist(x);
    const r = await x.runAction("commitCheckpoint", {}, { verify: { pre: async () => 0, post: async () => (await checkoutEnabled(x)) && (!en0 || (await historyText(x)) !== t0) }, timeout: 30000 });
    const n1 = await nHist(x);
    return { pass: r.pass, effectMs: r.effectMs, observed: `${r.observed}; Checkout row enabled ${en0} -> ${await checkoutEnabled(x)}; history text changed=${(await historyText(x)) !== t0}; commands ${n0}->${n1}` };
  }, { fresh: true });
  ckp("ckp.commit-noop", "History Commit Checkpoint with nothing uncommitted", "The Commit Checkpoint row and its button are disabled and name the reason (Nothing to commit / Nichts festzuschreiben); no checkpoint is written", { 2: [117], 3: [49] }, async x => {
    await x.panel("History", true);
    const row = x.page.locator('[id="panel:framework.panel.history/framework.history.commitCheckpoint"]').first();
    const run = x.page.locator('[id="panel:framework.panel.history/framework.history.commitCheckpoint/framework.history.commitCheckpoint.run"]').first();
    if (!(await row.count())) return { pass: false, observed: "the History panel has no Commit Checkpoint row" };
    const info = await row.evaluate(r => { const b = r.querySelector("button"); const described = id => id ? id.split(/\s+/).map(i => document.getElementById(i)?.textContent?.trim() ?? "").join(" ").trim() : ""; return { aria: r.getAttribute("aria-disabled"), text: r.innerText.replace(/\s+/g, " ").trim(), btnDisabled: !!b?.disabled || b?.getAttribute("aria-disabled") === "true", btnDescription: [b?.getAttribute("aria-description") ?? "", described(b?.getAttribute("aria-describedby")), b?.getAttribute("title") ?? ""].join(" ").trim(), rowDescription: described(r.getAttribute("aria-describedby")) }; });
    const reason = /nothing to commit|nichts festzuschreiben/i;
    const named = reason.test(info.text) || reason.test(info.rowDescription);
    const buttonNamed = reason.test(info.btnDescription) || reason.test(info.text);
    const docOf = l => l.filter(c => !/Panel/.test(c)), before = await x.commands(), wrote0 = await checkoutEnabled(x);
    const r = await x.runAction("commitCheckpoint", {}, { timeout: 6000 });
    const after = await x.commands(), wrote1 = await checkoutEnabled(x);
    const refused = !r.pass && /disabled/.test(r.observed);
    return { pass: info.aria === "true" && info.btnDisabled && named && buttonNamed && refused && docOf(after).length === docOf(before).length && wrote0 === wrote1, observed: `row aria-disabled=${info.aria}; button disabled=${info.btnDisabled}; reason in row=${named}; reason on button=${buttonNamed}; runner: ${r.observed}; document commands ${docOf(before).length}->${docOf(after).length} (panel commands ${before.length}->${after.length} ignored), checkpoint written ${wrote0}->${wrote1}; row text "${info.text.slice(0, 120)}"; parts ${[info.aria === "true", info.btnDisabled, named, buttonNamed, refused, docOf(after).length === docOf(before).length, wrote0 === wrote1]}` };
  }, { fresh: true });
  ckp("ckp.create-alternative", "Palette Create Alternative", "A new alternative row appears in the History alternative list, no vcs error", { 2: [118], 3: [51] }, async x => {
    const c = await commitAndWait(x); if (!c.pass) return { pass: false, observed: `precondition commit failed: ${c.observed}` };
    await x.panel("History", true); const before = await x.alternatives();
    const r = await x.runAction("createAlternative", {}, { verify: { pre: async () => 0, post: async () => { await x.panel("History", true); return (await x.alternatives()).length > before.length; } }, timeout: 30000 });
    const after = await x.alternatives(), added = after.filter(row => !before.some(b => b.id === row.id)).map(row => row.id);
    const bad = x.logs.filter(l => /no checkpoint for alternative/.test(l.text)).length;
    return { pass: r.pass && added.some(id => /^alternative-/.test(id)) && bad === 0, effectMs: r.effectMs, observed: `${r.observed}; alternatives ${before.length} -> ${after.length} (new ${added}); 'no checkpoint for alternative' errors=${bad}` };
  });
  ckp("ckp.switch-alternative", "Palette Switch Alternative", "The History alternative list marks the other alternative current and the former one not current after the switch", { 2: [119], 3: [52] }, async x => {
    let at = "start";
    try {
      const history = async () => { at = "history panel"; await x.panel("History", true); return x.alternatives(); };
      let rows = await history();
      if (rows.length < 2) {
        at = "commit"; const k = await commitAndWait(x); if (!k.pass) return { pass: false, observed: `commit: ${k.observed}` };
        at = "create"; const c = await x.runAction("createAlternative", {}, { verify: { pre: async () => 0, post: async () => (await history()).length >= 2 }, timeout: 30000 }); if (!c.pass) return { pass: false, observed: `createAlternative: ${c.observed}` };
        at = "settle"; await x.until(async () => { const r = await history(); return r.length >= 2 && r.some(a2 => a2.current); }, 30000, 100); rows = await history();
      }
      const from = rows.find(r => r.current), to = rows.find(r => !r.current);
      if (!from || !to) return { pass: false, observed: `alternatives ${JSON.stringify(rows)}` };
      at = "switch"; const r = await x.runAction("switchAlternative", { alternativeId: to.id }, { verify: { pre: async () => 0, post: async () => { const now = await history(); return now.find(a2 => a2.id === to.id)?.current === true && now.find(a2 => a2.id === from.id)?.current === false; } }, timeout: 30000 });
      return { pass: r.pass, effectMs: r.effectMs, observed: `${from.id} -> ${to.id}; ${r.observed}` };
    } catch (e) { return { pass: false, observed: `step "${at}": ${String(e.message ?? e).split("\n")[0].slice(0, 200)}` }; }
  });
  ckp("ckp.checkout", "History Checkout Checkpoint", "After commit, edit and checkout the document returns to the checkpoint (Nodes back to the committed count)", { 2: [120], 3: [53] }, async x => {
    await x.panel("Artifact", true);
    const m0 = await x.groupCount("Nodes");
    const p = await x.runAction("addNode", { x: 5, y: 5, z: 0 }, { verify: { pre: async () => 0, post: async () => (await x.groupCount("Nodes")) === m0 + 1 }, timeout: 60000 });
    await x.panel("Artifact", true); const c = await commitAndWait(x, false); await x.panel("Artifact", true); const n0 = await x.groupCount("Nodes");
    const e = await x.runAction("addNode", { x: 7, y: 7, z: 0 }, { verify: { pre: async () => 0, post: async () => (await x.groupCount("Nodes")) === n0 + 1 }, timeout: 60000 });
    const n1 = await x.groupCount("Nodes");
    const enabled = await x.until(() => checkoutEnabled(x), 15000, 60);
    const r = await x.runAction("checkoutCheckpoint", {}, { verify: { pre: async () => 0, post: async () => (await x.panel("Artifact", true), (await x.groupCount("Nodes")) === n0) }, timeout: 30000 });
    return { pass: p.pass && c.pass && e.pass && enabled >= 0 && r.pass, effectMs: r.effectMs, observed: `commit: ${c.pass}; edit: ${e.pass} Nodes ${n0}->${n1}; Checkout row enabled after ${enabled} ms; ${r.observed}; Nodes now ${await x.groupCount("Nodes")} (committed ${n0})` };
  });

  const exportArchive = async x => {
    let tDl = 0; const dl = x.page.waitForEvent("download", { timeout: 60000 }).then(dw => { tDl = Date.now(); return dw; }).catch(() => null);
    x.execAt = 0; await x.runAction("exportDocument", {}); const d1 = await dl; if (tDl && x.execAt) x.lat(tDl - x.execAt);
    if (!d1) return { pass: false, observed: "no download event" };
    const path = `${x.dirs.out}/export-${a.key}.semio-archive`; await d1.saveAs(path);
    const size = statSync(path).size; const pass = size > 0 && /\.semio-archive$/.test(d1.suggestedFilename()); if (pass) x.exported = path;
    return { pass, observed: `${d1.suggestedFilename()} ${size} bytes` };
  };
  add("io.export", "import-export", "Palette Export Document", "Download starts, file is a non-empty .semio-archive", { 2: [110], 3: [118] }, async x => {
    const r = await exportArchive(x); return { pass: r.pass, observed: r.observed };
  }, { timeout: 120000 });
  add("io.import-probe-json", "import-export", "Import Document with a JSON probe", "Rejected with a message, model unchanged, app alive", { 2: [111], 3: [119] }, async x => {
    const path = `${x.dirs.out}/probe-${a.key}.json`; writeFileSync(path, JSON.stringify({ probe: true }));
    const c0 = await x.counts(); const mark = x.mark();
    const picked = await x.importFile(path); if (!picked.ok) return { pass: false, observed: picked.why };
    const ta = Date.now(); const alert = await x.waitAlert(/./, 15000); if (alert) x.lat(Date.now() - ta); const warned = x.logs.slice(mark).some(l => /import-unreadable|import-failed/.test(l.text)); const msg = alert; const con = x.consoleSince(mark);
    await x.toSummary(); const c1 = await x.counts();
    return { pass: JSON.stringify(c0) === JSON.stringify(c1) && !!msg && warned, observed: `alert=${JSON.stringify(msg)} refusalLogged=${warned} consoleErrors=${con.errors} ${con.first.join("|").slice(0, 160)} counts same=${JSON.stringify(c0) === JSON.stringify(c1)}` };
  });
  add("io.import-archive", "import-export", "Import the exported archive", "Archive restored (counts equal), edits still work", { 2: [111], 3: [120] }, async x => {
    if (!x.exported) { const r = await exportArchive(x); if (!r.pass) return { pass: false, observed: `own export failed: ${r.observed}` }; }
    const c0 = await x.counts(); const mark = x.mark();
    const picked = await x.importFile(x.exported); if (!picked.ok) return { pass: false, observed: picked.why };
    const opened = await x.waitAlert(/Opened .* as a new document|als neues Dokument geöffnet/, 240000); if (!opened) return { pass: false, observed: "no 'Opened as a new document' notice after the import" };
    await x.until(async () => a.pending.test(await x.caption()), 5000, 100);
    const settled = await x.solved(200000); await x.toSummary(); const c1 = await x.counts();
    const edit = await x.editField(a.rows.node, "X", { keys: ["node.x"], value: 6.25, group: "Nodes" }); const con = x.consoleSince(mark);
    return { pass: settled >= 0 && JSON.stringify(c0) === JSON.stringify(c1) && edit.pass && con.fatal === 0, observed: `solved=${settled} ms; counts ${JSON.stringify(c0)} -> ${JSON.stringify(c1)}; edit: ${edit.observed}; fatal=${con.fatal} ${con.fatalFirst.join("|")}` };
  }, { timeout: 420000, settleBudgetMs: 120000 });

  add("clip.copy-paste", "clipboard", "Select element, Copy, Paste", "Copy changes nothing, Paste adds exactly one new element (count +1, one new id), the clipboard is reported", { 2: [107], 3: [116] }, async x => {
    await x.selectRow(a.rows.element, { group: "Elements" }); await x.panel("Artifact", true);
    const ids0 = await x.entityIds("Elements"), e0 = await x.groupCount("Elements");
    await x.page.evaluate(() => navigator.clipboard.writeText("matrix-sentinel")).catch(() => {});
    const c = await x.runAction("copy", {}); const e1 = await x.groupCount("Elements"), clip = await x.clipboardText();
    const p = await x.runAction("paste", {}, { verify: { pre: async () => 0, post: async () => (await x.groupCount("Elements")) === e0 + 1 }, timeout: 120000 });
    const ids1 = await x.entityIds("Elements"), added = ids1.filter(i => !ids0.includes(i)), listed = ids0.length > 0 && ids1.length > 0;
    const clipNote = clip === "matrix-sentinel" ? "system clipboard untouched (internal clipboard)" : /^unreadable/.test(clip) ? clip : `system clipboard now ${clip.length} chars: ${JSON.stringify(clip.slice(0, 80))}`;
    return { pass: c.pass && e1 === e0 && p.pass && (!listed || added.length === 1), effectMs: p.effectMs, observed: `copy: ${c.observed} | elements after copy ${e1} (before ${e0}) | ${clipNote} | paste: ${p.observed} | new ids [${added}]` };
  }, { timeout: 420000 });
  add("clip.cut-paste", "clipboard", "Select element, Cut, Paste", "Element removed on Cut (count -1, id gone), returns on Paste", { 2: [107], 3: [117] }, async x => {
    await x.selectRow(a.rows.element2, { group: "Elements" }); const id = (await x.selIds())[0], e0 = await x.groupCount("Elements"), ids0 = await x.entityIds("Elements");
    const c = await x.runAction("cut", {}, { verify: { pre: async () => 0, post: async () => (await x.groupCount("Elements")) === e0 - 1 }, timeout: 120000 });
    const gone = !(await x.entityIds("Elements")).includes(id), listed = ids0.includes(id);
    const p = await x.runAction("paste", {}, { verify: { pre: async () => 0, post: async () => (await x.groupCount("Elements")) === e0 }, timeout: 120000 });
    return { pass: c.pass && p.pass && (!listed || gone), observed: `cut ${id}: ${c.observed} (id gone from tree=${gone}) | paste: ${p.observed}` };
  }, { timeout: 420000 });

  return K.filter(k => !k.skipIf).filter(k => !k.skip);
}

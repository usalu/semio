// 🔂️ One round over the published norms site: node site-round.mjs [--url U] [--norms a,b] [--only check,check] [--jobs 2] [--out DIR] [--fresh]
import { appendFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const option = (name, fallback) => { const at = process.argv.indexOf(`--${name}`); return at < 0 ? fallback : process.argv[at + 1]; };
const { chromium } = await import("playwright");
const NORMS = ["din4108", "din16798", "din18599", "en1990", "en1991", "en1992", "en1993", "en1994", "en1995", "en1996", "en1997", "en1998", "en1999", "iso16757", "vdi3805"];
const url = option("url", "http://127.0.0.1:8800"), out = option("out", join(here, "🗑️generated", "site-round")), jobs = Number(option("jobs", "2"));
const norms = option("norms", NORMS.join(",")).split(","), only = option("only", "")?.split(",").filter(Boolean);
const harness = readFileSync(join(here, existsSync(join(here, "site-round-recheck.js")) ? "site-round-recheck.js" : "recheck.js"), "utf8");
const BROKEN = /could not be drawn.{0,120}|no longer updating.{0,80}|konnte nicht gezeichnet.{0,120}|nicht mehr aktualisiert.{0,80}/;
const LOUD = /terminal|trap|Invariant|panicked|poll\.failed|too-large|refused/i;
const sleep = ms => new Promise(done => setTimeout(done, ms));
const short = value => String(typeof value === "string" ? value : JSON.stringify(value)).replace(/[▚▒┃░█|\n]+/g, " ").replace(/\s+/g, " ").slice(0, 260);
const verdict = (passed, detail) => ({ verdict: passed ? "pass" : "FAIL", detail: short(detail) });

const inPage = (call, judge) => async ({ page, norm }) => {
  await page.goto(url);
  await sleep(2000);
  await page.evaluate(harness);
  return judge(await page.evaluate(call, norm), norm);
};
const summary = result => verdict(result.passed, result.failed ?? result.results);
const results = result => {
  const ran = result.results.filter(r => !r.skipped);
  return ran.length ? verdict(ran.every(r => r.passed), ran.filter(r => !r.passed).length ? ran.filter(r => !r.passed) : `${ran.length} ok`) : { verdict: "n/a", detail: short(result.results[0]?.skipped ?? "no case") };
};
const SIGN = [[/\bfail/i, "✗"], [/\bopen\b/i, "?"], [/\bmet\b/i, "✓"]];
const unsafe = result => result.results.map(r => {
  const after = r.shown ?? [], marks = text => text.match(/\d+\.\d+|\d+ %/g) ?? [], old = marks(r.old ?? ""), wanted = marks(r.expected ?? ""), sign = SIGN.find(([word]) => word.test(r.expected ?? ""))?.[1];
  const stuck = (r.done ?? []).filter(line => /not found|by hand/.test(line));
  const reached = after.some(line => line.startsWith(sign) && wanted.every(mark => line.includes(mark)) && !(r.before ?? []).includes(line));
  const state = stuck.length ? "check" : sign && wanted.length && reached ? "new" : old.some(mark => after.join(" ").includes(mark)) ? "OLD" : "check";
  return { name: `unsafe ${r.row}`, verdict: state, detail: `old ${r.old} / expected ${r.expected} | before: ${short((r.before ?? []).join(" ¦ ") || "-")} | after: ${short(stuck.join("; ") || after.join(" ¦ ") || "-")}` };
});

const screen = async (page, norm, viewport = { width: 1600, height: 1200 }) => {
  await page.setViewportSize(viewport);
  await page.goto(`${url}/?v=${Date.now()}#${norm}`);
  await page.waitForSelector("[role=treeitem]", { timeout: 60000 }).catch(() => {});
  await quiet(page, 20000, 2500);
};
const quiet = (page, max = 8000, still = 1500) => page.evaluate(([max, still]) => new Promise(done => {
  let last = performance.now();
  const start = last, observer = new MutationObserver(() => (last = performance.now()));
  observer.observe(document.body, { subtree: true, childList: true, characterData: true, attributes: true });
  const poll = setInterval(() => { if (performance.now() - start < max && performance.now() - last < still) return; clearInterval(poll); observer.disconnect(); done(); }, 150);
}), [max, still]);
const broken = async page => (await page.evaluate(() => document.body.textContent)).match(BROKEN)?.[0];
const numberField = page => page.locator('[data-surface-window-id] [role=treeitem][id*="norm-inputs."] input:visible').filter({ hasNot: page.locator("[placeholder]") });
const firstNumber = async (page, skip = 0) => {
  const fields = numberField(page), seen = new Set();
  for (let i = 0; i < Math.min(await fields.count(), 40); i++) {
    if (!/^[1-9]\d*([.,]\d+)?$/.test(await fields.nth(i).inputValue())) continue;
    const id = await fields.nth(i).evaluate(e => e.closest("[role=treeitem]").id), path = id.split(/norm-inputs[.-]|field\./).pop();
    if (!seen.has(path) && seen.add(path).size > skip) return page.locator(`[id="${id}"] input`).first();
  }
  return null;
};
const enter = async (page, field, value) => { await field.fill(value); await field.press("Enter"); await quiet(page, 20000, 2000); };

const HEIGHTS = [600, 900, 1200, 1600, 2400];
const NESTED = { en1994: ["beams[id=beam-B1].actions[id=Q-office].qAreaPa"], en1995: ["members[id=beam-B1].actions[id=g].qLineNPerM", "connections[id=conn-C1].actions[id=g].fKN"], en1996: ["walls[id=wall-north].loadCases[id=ulsinz].gKSlabN"] };
const LATER = { vdi3805: ["Product families", /Product family ACT/], iso16757: [null, /CV series/] };
const HISTORY_ROW = { en1996: /wall-north/ };
const open_ = async (page, norm) => {
  await screen(page, norm);
  if (!HISTORY_ROW[norm]) return;
  await page.locator("[data-surface-window-id$=-outliner] [role=treeitem][aria-selected]").filter({ hasText: HISTORY_ROW[norm] }).first().locator("[data-slot=tree-label]").first().click({ timeout: 8000 });
  await quiet(page);
};
// 🙅️ The console lines a check provokes on purpose: a value the document refuses, and an export whose document is left while it runs.
const REFUSALS = /(setField|hostEvent) refused: [^—]*— norm\.editor\.(value-refused|whole-number)/, LEFT = /export\w+ refused: instance-retired/;
// 📇️ Keys a document's own source records carry: the viewer shows them as data.
const SOURCE_KEYS = { vdi3805: ["pressure_class", "connection_type", "authority_min", "authority_max"] };
// 🔤️ Names that are the program's and not the visitor's: camelCase, snake_case, a selector or a dotted data path; registry ids (ndp.…) are the reference a reviewer needs.
const INTERNAL = /\b[a-z]{2,}[A-Z][A-Za-z0-9]*\b|\b[a-z]{2,}_[a-z_]+\b|\[id=[^\]]*\]|\b[a-z]{3,}(\[\])?\.[a-z]{2,}[A-Z]\w*/g;
/** 📜️ Every text a visitor can scroll to in any window: each scrollable area page by page. */
const everyText = page => page.evaluate(async () => {
  const sleep = ms => new Promise(done => setTimeout(done, ms)), seen = new Set();
  for (const window_ of document.querySelectorAll("[data-surface-window-id]")) {
    const read = () => window_.innerText.split("\n").forEach(line => seen.add(line));
    read();
    for (const pane of [window_, ...window_.querySelectorAll("*")].filter(e => e.scrollHeight > e.clientHeight + 5 && /auto|scroll/.test(getComputedStyle(e).overflowY)).slice(0, 4)) {
      for (let top = 0, i = 0; i < 40 && top < pane.scrollHeight; i++, top += Math.max(100, pane.clientHeight - 60)) { pane.scrollTop = top; await sleep(300); read(); }
      pane.scrollTop = 0;
    }
  }
  return [...seen];
});
const visibleNames = async ({ page, norm }) => {
  await screen(page, norm, { width: 1600, height: 2400 });
  const raw = [...new Set((await everyText(page)).flatMap(line => line.replace(/ndp\.[\w.-]+/g, "").match(INTERNAL) ?? []))].filter(name => !SOURCE_KEYS[norm]?.includes(name)).slice(0, 12);
  return verdict(!raw.length && !(await broken(page)), raw.length ? raw : "no internal names");
};
const MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const WITH_GRIPS = ["din4108", "en1992", "en1993"];
/** ⌨️ Tab until the focused element matches, keyboard only. */
const tabTo = async (page, pattern, most = 200) => {
  for (let i = 0; i < most; i++) {
    await page.keyboard.press("Tab");
    const text = await page.evaluate(() => `${document.activeElement?.getAttribute("aria-label") ?? ""} ${document.activeElement?.textContent ?? ""}`.slice(0, 160));
    if (pattern.test(text)) return text.trim();
  }
  return null;
};
const CHECKS = [
  { name: "settle", run: inPage(n => round.settle([n]), summary) },
  { name: "refused value", expects: REFUSALS, run: inPage(n => round.refused([n]), results) },
  { name: "integers", norms: ["din16798", "din18599", "en1991", "en1996", "en1997"], run: inPage(n => round.integers([n]), summary) },
  { name: "overtaken", run: inPage(n => round.overtaken([n]), results) },
  { name: "catalogue", run: inPage(n => round.catalogue([n]), results) },
  { name: "zeros", norms: ["din18599", "en1998"], run: inPage(n => round.zeros([n]), summary) },
  { name: "unsafe", minutes: 20, run: inPage(n => round.unsafe([n]), unsafe) },
  { name: "files", run: inPage(n => round.files([n]), r => verdict(!r.failed.length, r.failed.length ? r.failed : `${r.results.length} commands`)) },
  { name: "step downloads", expects: LEFT, norms: ["iso16757"], run: inPage(() => round.stepDownloads(), r => r.results.map(row => ({ name: row.name, verdict: row.verdict ?? (row.passed ? "pass" : "FAIL"), detail: short(row.detail) }))) },
  { name: "nested reach", norms: Object.keys(NESTED), run: async context => {
    const missing = [];
    for (const path of NESTED[context.norm]) await inPage(async ([n, p]) => { await round.open(n); return Boolean(await round.reach(p)); }, found => found || missing.push(path))({ ...context, norm: [context.norm, path] });
    return verdict(!missing.length, missing.length ? `not reached: ${missing}` : `${NESTED[context.norm].length} fields`);
  } },
  { name: "history", expects: REFUSALS, run: async ({ page, norm }) => {
    let refused = 0, taken = 0, field, held;
    page.on("console", message => { if (/setField refused|hostEvent refused/.test(message.text())) refused++; });
    for (let skip = 0; skip < 4; skip++) {
      await open_(page, norm);
      field = await firstNumber(page, skip);
      if (!field) return { verdict: "n/a", detail: "no number field takes an edit in the opening view" };
      held = await field.inputValue();
      const before = refused;
      await enter(page, field, String(Math.round(Number(held.replace(",", ".")) * 2)));
      await sleep(3000);
      if (refused === before) { taken = skip; break; }
      field = null;
    }
    if (!field) return { verdict: "FAIL", detail: `${refused} edits refused` };
    await open_(page, norm);
    field = await firstNumber(page, taken);
    held = await field.inputValue();
    const values = [2, 3, 4].map(factor => String(Math.round(Number(held.replace(",", ".")) * factor)));
    for (const value of values) await enter(page, field, value);
    const last = await field.inputValue(), times = {};
    const timed = async (name, act) => { const start = Date.now(); await act(); await quiet(page, 30000, 1000); times[name] = Date.now() - start - 1000; };
    await timed("open", () => page.getByText("History", { exact: true }).or(page.getByText("Verlauf", { exact: true })).last().click({ force: true }));
    const entries = page.locator('[role=treeitem][id*="framework.history.commands"][id*="framework.history.entry."]');
    if (await entries.count() < 3) return verdict(false, `history lists ${await entries.count()} edits of 3`);
    const label = (await entries.last().locator("[data-slot=tree-label]").first().textContent()).trim(), entry = page.getByText(label, { exact: true }).last(), edit = page.getByText(/^(Edit|Bearbeiten)$/).last();
    for (let i = 0; i < 3 && !(await edit.locator("xpath=ancestor::*[contains(@id,'framework.history')]").count()); i++) { await entry.click(); await sleep(1500); }
    await timed("edit step", () => edit.click({ timeout: 8000 }));
    const draft = page.locator('[id*="framework.panel.history"] input:not([placeholder])').first();
    if (await draft.count()) await timed("draft", () => enter(page, draft, values[0]));
    await timed("accept", () => page.getByText("Accept draft", { exact: true }).click({ timeout: 8000 }));
    await page.getByText("Exit history editing", { exact: true }).click({ timeout: 8000 }).catch(() => {});
    await quiet(page);
    await timed("undo", () => page.locator('[id$="framework.history.undo"]').first().click({ timeout: 8000 }));
    await timed("redo", () => page.locator('[id$="framework.history.redo"]').first().click({ timeout: 8000 }));
    const after = await field.inputValue().catch(() => "?"), fault = await broken(page);
    return verdict(after === last && !fault, `value ${after} (expected ${last}) ms ${JSON.stringify(times)} ${fault ?? ""}`);
  } },
  { name: "selection kept", norms: Object.keys(LATER), run: async ({ page, norm }) => {
    await screen(page, norm, { width: 1600, height: 1400 });
    const [tab, wanted] = LATER[norm];
    if (tab) await page.locator("button").filter({ hasText: new RegExp(`^${tab}$`) }).first().click({ force: true, timeout: 8000 });
    await quiet(page);
    await page.locator("[data-surface-window-id] [role=treeitem][aria-selected] [data-slot=tree-label]").filter({ hasText: wanted }).first().click({ timeout: 8000 });
    await quiet(page);
    const shown = () => page.evaluate(() => [...document.querySelectorAll("[data-surface-window-id]:not([data-surface-window-id$=checks])")].flatMap(w => { const rows = [...w.querySelectorAll("[role=treeitem]")]; return [...rows.filter(e => e.getAttribute("aria-selected") === "true"), ...rows.filter(e => /^(Variant|Product|Variante|Produkt):/.test(e.textContent)).slice(0, 1)].map(e => `${w.dataset.surfaceWindowId.split("-").at(-1)}: ${e.textContent.slice(0, 200)}`); }));
    const before = await shown(), fields = page.locator("[data-surface-window-id] input:visible"), count = await fields.count();
    let field = null;
    for (let i = 0; i < count && !field; i++) if (/^[1-9]\d*([.,]\d+)?$/.test(await fields.nth(i).inputValue())) field = fields.nth(i);
    for (let i = 0; i < count && !field; i++) if ((await fields.nth(i).inputValue()).trim() && !(await fields.nth(i).getAttribute("placeholder"))) field = fields.nth(i);
    if (!field) return { verdict: "check", detail: short(`no filled field after selecting ${wanted}: ${before}`) };
    const held = await field.inputValue();
    await enter(page, field, /^\d+([.,]\d+)?$/.test(held) ? String(Math.round(Number(held.replace(",", ".")) * 2)) : `${held} x`);
    const after = await shown();
    const typed = await field.inputValue().catch(() => held), unedited = JSON.stringify(after).split(typed).join(held);
    return verdict(before.length > 0 && (JSON.stringify(before) === JSON.stringify(after) || JSON.stringify(before) === unedited), { before, after });
  } },
  { name: "viewer names", run: async ({ page, norm, language }) => {
    await screen(page, norm);
    await page.getByText(/^(Viewer|Betrachter)/).first().click({ timeout: 8000 });
    await quiet(page, 20000, 2500);
    const raw = await page.evaluate(() => [...new Set([...document.querySelectorAll("[data-surface-window-id]")].flatMap(w => w.innerText.match(/\b[a-z]{2,}[A-Z][A-Za-z0-9]*\b|\b[a-z]{2,}_[a-z_]+\b/g) ?? []))].slice(0, 12)).then(found => found.filter(name => !SOURCE_KEYS[norm]?.includes(name)));
    return verdict(!raw.length && !(await broken(page)), raw.length ? raw : "no raw names");
  } },
  { name: "visible names", run: visibleNames },
  { name: "visible names de", locale: "de-DE", run: visibleNames },
  { name: "months", norms: ["din18599"], run: async ({ page, norm }) => {
    await screen(page, norm, { width: 1600, height: 2400 });
    const group = page.locator("[data-surface-window-id$=-properties] [data-slot=tree-section-row], [data-surface-window-id$=-properties] [role=treeitem][aria-expanded=false]").filter({ hasText: /climate|Klima/i }).first();
    if (await group.count()) await group.locator("[data-slot=tree-label]").first().click({ timeout: 8000 });
    await quiet(page, 20000, 2500);
    const texts = (await everyText(page)).join(" | "), missing = MONTHS.flatMap(month => [`${month} θ_e`, `${month} G_h`]).filter(name => !texts.includes(name));
    return verdict(!missing.length, missing.length ? `missing ${missing.length}: ${missing.slice(0, 4)}` : "24 monthly fields named");
  } },
  { name: "grip buttons", norms: WITH_GRIPS, run: async ({ page, norm }) => {
    await screen(page, norm);
    const entity = page.locator("[data-surface-window-id$=-outliner] [role=treeitem][aria-selected] [data-slot=tree-label]").first();
    if (await entity.count()) await entity.click({ timeout: 8000 });
    await quiet(page);
    await page.locator("[data-surface-window-id$=-viewport] canvas").first().focus().catch(() => {});
    const group = await tabTo(page, /Move with buttons/);
    if (!group) return verdict(false, "no 'Move with buttons' in the keyboard order after the viewport");
    await page.keyboard.press("Enter");
    await quiet(page);
    const values = () => page.locator('[id$="norm-viewport-touch.values"]').first().innerText().catch(() => "");
    const before = await values(), button = await tabTo(page, /(decrease|increase) (by|to) /, 20);
    if (!button) return verdict(false, "no named step button after the group");
    await page.keyboard.press("Enter");
    await quiet(page, 20000, 2500);
    const after = await values();
    return verdict(before !== after && !(await broken(page)), `${button} | ${before} -> ${after}`);
  } },
  { name: "negative floor area", norms: ["en1991"], expects: /(setField|hostEvent) refused/, run: async ({ page, norm }) => {
    await page.goto(url);
    await sleep(2000);
    await page.evaluate(harness);
    const id = await page.evaluate(async norm => { await round.open(norm); return (await round.reach("floors[id=office-l1].area"))?.id; }, norm);
    if (!id) return verdict(false, "floor area field not reached");
    const input = page.frameLocator("iframe").locator(`[id="${id}"] input`).first(), held = await input.inputValue();
    await input.evaluate(node => { node.scrollIntoView({ block: "center" }); node.focus(); node.select(); });
    await page.keyboard.type("-1", { delay: 150 });
    await page.keyboard.press("Enter");
    await sleep(8000);
    const shown = await input.inputValue(), marked = (await input.getAttribute("aria-invalid")) === "true";
    return verdict(marked && (shown === held || shown === "-1"), { held, shown, marked });
  } },
  { name: "heights", run: async ({ page, norm }) => {
    const bad = [];
    await screen(page, norm);
    for (const height of HEIGHTS) { await page.setViewportSize({ width: 1600, height }); await quiet(page, 15000, 2000); const fault = await broken(page); if (fault) bad.push(`${height}px: ${fault}`); }
    return verdict(!bad.length, bad.length ? bad : HEIGHTS.join(" "));
  } },
  { name: "themes", run: async ({ page, norm, shot }) => {
    const grounds = [];
    for (const colorScheme of ["light", "dark"]) {
      await page.emulateMedia({ colorScheme });
      await screen(page, norm);
      grounds.push(await page.evaluate(() => [...document.querySelectorAll("body, [data-surface-window-id], [data-slot=window-body]")].map(e => getComputedStyle(e).backgroundColor).find(c => c !== "rgba(0, 0, 0, 0)")));
      await page.screenshot({ path: shot(colorScheme) });
    }
    return verdict(grounds[0] !== grounds[1] && !(await broken(page)), `light ${grounds[0]} dark ${grounds[1]}`);
  } },
  { name: "mobile", viewport: { width: 390, height: 844 }, touch: true, run: async ({ page, norm, shot }) => {
    await screen(page, norm, { width: 390, height: 844 });
    await page.screenshot({ path: shot("mobile") });
    const seen = await page.evaluate(() => ({ wide: document.scrollingElement.scrollWidth, windows: [...document.querySelectorAll("[data-surface-window-id]")].filter(e => e.getBoundingClientRect().width > 100).length }));
    const fault = await broken(page);
    return verdict(seen.wide <= 391 && seen.windows > 0 && !fault, `page width ${seen.wide}, windows ${seen.windows} ${fault ?? ""}`);
  } },
  ...[["german", "de-DE", /Datei/, /\b(File|Checks|Properties|Summary)\b/], ["english", "en-US", /File/, /\b(Datei|Nachweise|Eigenschaften|Zusammenfassung)\b/]].map(([name, locale, own, foreign]) => ({ name, locale, run: async ({ page, norm, shot }) => {
    await screen(page, norm);
    const text = await page.evaluate(() => document.body.innerText);
    await page.screenshot({ path: shot(name) });
    return verdict(own.test(text) && !foreign.test(text), own.test(text) ? text.match(foreign)?.[0] ?? "no foreign chrome words" : "menu not translated");
  } })),
  { name: "bridge 41", norms: ["en1994"], run: inPage(async () => {
    await round.open("en1994");
    const loaded = await round.pick("Composite Bridge Girder");
    await round.quiet(30000, 3000);
    return { loaded, lines: await round.checks() };
  }, r => verdict(r.loaded && r.lines.filter(line => /EN 199/.test(line)).length >= 41, `example ${r.loaded ? "loaded" : "NOT loaded"}, ${r.lines.filter(line => /EN 199/.test(line)).length} check rows, expected 41`)) },
  { name: "labels after edit", norms: ["en1992"], run: async ({ page, norm }) => {
    await screen(page, norm, { width: 1600, height: 1600 });
    await page.locator('[data-surface-window-id$=-outliner] [role=treeitem]').filter({ hasText: /^col-C1/ }).locator("[data-slot=tree-label]").first().click({ timeout: 8000 });
    await quiet(page);
    const labels = () => page.locator('[data-surface-window-id$=-properties] [role=treeitem][id*="norm-inputs."] [data-slot=tree-label]').allTextContents();
    const before = await labels(), field = await firstNumber(page);
    if (!field) return { verdict: "check", detail: "no number field for col-C1" };
    await enter(page, field, String(Math.round(Number((await field.inputValue()).replace(",", ".")) * 2)));
    const after = await labels(), lost = before.filter(label => !after.includes(label));
    return verdict(before.length > 0 && !lost.length, lost.length ? { lost: lost.slice(0, 6) } : `${before.length} labels kept`);
  } },
];

mkdirSync(out, { recursive: true });
const log = join(out, "round.jsonl"), table = join(out, "round.md");
if (process.argv.includes("--fresh")) rmSync(log, { force: true });
const rows = () => (existsSync(log) ? readFileSync(log, "utf8").split("\n").filter(Boolean).map(JSON.parse) : []);
const done = new Set(rows().map(row => row.task));
const write = () => {
  const all = rows().filter(row => row.name), count = state => all.filter(row => row.verdict === state).length;
  writeFileSync(table, [`# Round on ${url}`, "", ["pass", "FAIL", "new", "OLD", "check", "n/a"].map(state => `${state} ${count(state)}`).join(", "), "", "| norm | check | verdict | s | detail |", "|---|---|---|---|---|",
    ...all.sort((a, b) => a.norm.localeCompare(b.norm) || a.name.localeCompare(b.name)).map(row => `| ${row.norm} | ${row.name} | ${row.verdict} | ${row.seconds} | ${row.detail} |`)].join("\n") + "\n");
};
const queue = CHECKS.flatMap(check => norms.filter(norm => (check.norms ?? NORMS).includes(norm) && (!only.length || only.includes(check.name))).map(norm => ({ check, norm }))).filter(({ check, norm }) => !done.has(`${norm} ${check.name}`));
const WEIGHT = ["unsafe", "refused value", "zeros", "integers", "step downloads", "files", "nested reach", "bridge 41"], LOOKS = ["themes", "mobile", "heights"];
const weight = ({ check }) => (WEIGHT.includes(check.name) ? WEIGHT.indexOf(check.name) : WEIGHT.length + (LOOKS.includes(check.name) ? 1 : 0));
queue.sort((a, b) => weight(a) - weight(b));
let browser = await chromium.launch({ channel: "chrome", headless: true, args: ["--use-angle=metal", "--enable-gpu"], handleSIGINT: false, handleSIGTERM: false, handleSIGHUP: false });
const started = Date.now();
console.log(`${queue.length} tasks, ${jobs} at a time, table ${table}`);
const work = async () => {
  for (let task; (task = queue.shift()); ) {
    const { check, norm } = task, begun = Date.now(), said = [];
    let context, rowsOfTask;
    try {
      context = await browser.newContext({ viewport: check.viewport ?? { width: 1600, height: 2400 }, locale: check.locale ?? "en-US", hasTouch: check.touch, acceptDownloads: true });
      const page = await context.newPage();
      page.on("pageerror", error => said.push(error.message));
      page.on("console", message => { if (message.type() === "error" || LOUD.test(message.text())) said.push(message.text()); });
      let timer;
      const made = await Promise.race([check.run({ page, norm, shot: name => join(out, `${norm}-${name}.png`) }), new Promise((_, fail) => (timer = setTimeout(() => fail(Error("no result in time")), (check.minutes ?? 6) * 60000)))]).finally(() => clearTimeout(timer));
      rowsOfTask = [made].flat().map(row => ({ name: check.name, ...row }));
    } catch (error) {
      await context?.pages()[0]?.screenshot({ path: join(out, `${norm}-${check.name}-error.png`) }).catch(() => {});
      rowsOfTask = [{ name: check.name, verdict: "ERROR", detail: short(error.message) }];
      if (!browser.isConnected()) browser = await chromium.launch({ channel: "chrome", headless: true, args: ["--use-angle=metal", "--enable-gpu"], handleSIGINT: false, handleSIGTERM: false, handleSIGHUP: false });
    }
    await context?.close().catch(() => {});
    const loud = [...new Set(said.filter(text => !/beforeunload|favicon|interaction selection lost reason=validate-state-pruned/.test(text) && !check.expects?.test(text)))];
    if (loud.length) rowsOfTask.push({ name: `console (${check.name})`, verdict: "FAIL", detail: short(loud.slice(0, 3)) });
    const seconds = Math.round((Date.now() - begun) / 1000);
    for (const row of rowsOfTask) appendFileSync(log, JSON.stringify({ task: `${norm} ${check.name}`, norm, seconds, ...row }) + "\n");
    write();
    console.log(`${Math.round((Date.now() - started) / 1000)} s  ${norm} ${check.name}: ${rowsOfTask.map(row => row.verdict).join(" ")}  (${queue.length} left)`);
  }
};
await Promise.all(Array.from({ length: jobs }, work));
await browser.close();
write();

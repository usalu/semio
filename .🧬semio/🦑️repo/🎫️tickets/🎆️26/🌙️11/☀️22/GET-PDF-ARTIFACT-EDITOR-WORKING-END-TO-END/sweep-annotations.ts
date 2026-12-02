import { python } from "./command-python.ts";
import { clickUncovered, fixtures, runSteps, session, verdicts } from "./journey-kit.ts";
import type { Browser } from "playwright";
import { join } from "node:path";
const doc = join(fixtures, "ann-doc.pdf");
const oracle = (...args: string[]) => { const run = Bun.spawnSync([...python, join(import.meta.dir, "oracle-annotations.py"), ...args], { stdout: "pipe", stderr: "pipe" }); return { ok: run.exitCode === 0, output: `${run.stdout.toString()}${run.stderr.toString()}`.slice(-1500) }; };
type Pane = Awaited<ReturnType<typeof session>>;
const annotationButtons = '[id$="/pdf-text-layer"] button[id*="/pdf-text-layer-p0-a"]';
const fixtureFirstPageAnnotations = 5;
const annRows = async (pane: Pane) => pane.page.locator(annotationButtons).filter({ hasText: /^(Annotation|Anmerkung)(?:\s*:|\s*$)/u }).count();
const awaitAnnRows = async (pane: Pane, count: number) => {
  await pane.page.waitForFunction(({ selector, count }) => [...document.querySelectorAll(selector)].filter(element => /^(Annotation|Anmerkung)(?:\s*:|\s*$)/u.test((element.textContent ?? "").trim())).length === count, { selector: annotationButtons, count }, { timeout: 15_000 }).catch(() => undefined);
  return annRows(pane);
};
const wait = (pane: Pane, ms = 1500) => pane.page.waitForTimeout(ms);
const NUMBERS: Record<string, string[]> = { "set-annotation": ["x", "y", "width", "height"], "set-annotation-style": ["x", "red", "green", "blue"], "set-annotation-border": ["x", "y", "width"], "set-annotation-markup": ["x"], "set-annotation-kind": ["x", "y", "width", "height", "red", "green", "blue"], "set-form-settings": ["x"], "set-field-data": ["x"], "set-resource-detail": ["x", "y", "width", "height", "red", "green", "blue"], "set-optional-content": ["x"], "set-pattern": ["x", "y", "width", "height"], "set-font-metrics": ["x", "y"], "set-form-content": ["x", "y", "width", "height"], "set-glyph": ["x", "y", "width", "height"], "set-page-extra": ["x", "y"], "set-graphics-state": ["x", "y"], "create-annotation": ["x", "y", "width", "height", "red", "green", "blue"] };
const complete = (id: string, args: Record<string, string>) => ({ ...Object.fromEntries((NUMBERS[id] ?? []).map(key => [key, "0"])), ...args });
const refusal = async (pane: Pane, id: string, args: Record<string, string>) => {
  const cursor = (await pane.notices()).length;
  const r = await pane.act(id, complete(id, args));
  await wait(pane, 1500);
  const alerts = await pane.page.evaluate(() => [...document.querySelectorAll('[data-semio-transient-notice]')].map(e => `${e.getAttribute("role")}|${e.getAttribute("data-notice-code")}|${(e.firstChild?.textContent ?? "").trim()}`));
  const reason = await pane.page.evaluate((selector) => { const button = document.querySelector(selector); const ids = (button?.getAttribute("aria-describedby") ?? "").split(" ").filter(Boolean); return ids.map(id => document.getElementById(id)?.textContent?.trim() ?? "").join(" ").slice(0, 160); }, await pane.executeSelector(id));
  return { alerts, notices: (await pane.notices()).slice(cursor), covered: r.covered, executeState: r.executeState, reason };
};
async function create(browser: Browser, language: "en" | "de" = "en") {
  const prefix = language === "de" ? "de " : "";
  const pane = await session(browser, language === "de" ? "de-DE" : "en-US", `create-${language}`);
  try {
    await pane.open(doc);
    const before = await awaitAnnRows(pane, fixtureFirstPageAnnotations);
    const specs: [string, Record<string, string>][] = [
      ["highlight", { page: "1", object: "highlight", text: "Rail hl", x: "72", y: "650", width: "200", height: "14" }],
      ["underline", { page: "1", object: "underline", text: "Rail ul", x: "72", y: "630", width: "200", height: "14" }],
      ["strikeOut", { page: "1", object: "strikeOut", text: "Rail so", x: "72", y: "610", width: "200", height: "14" }],
      ["squiggly", { page: "1", object: "squiggly", text: "Rail sq", x: "72", y: "590", width: "200", height: "14" }],
      ["ink", { page: "1", object: "ink", text: "", extra: "300,300,350,350;350,350,400,300", width: "3" }],
      ["linkUri", { page: "1", object: "link", text: "https://example.test/rail", x: "300", y: "100", width: "100", height: "20" }],
      ["linkPage", { page: "1", object: "link", text: "page:2", x: "300", y: "140", width: "100", height: "20" }],
      ["note", { page: "1", object: "note", text: "Rail note", x: "100", y: "600", width: "20", height: "20", red: "0", green: "0", blue: "0" }],
    ];
    const log: Record<string, unknown>[] = [];
    let count = before;
    for (const [name, args] of specs) {
      const r = await pane.act("create-annotation", args);
      const now = await awaitAnnRows(pane, count + 1);
      log.push({ name, grew: now - count, covered: r.covered });
      count = now;
    }
    await pane.shot(`create-${language}-all`);
    verdicts.push({ step: `${prefix}create-annotation rail: all 8 kinds add a text-layer row`, pass: before === fixtureFirstPageAnnotations && log.every(l => l.grew === 1 && !l.covered), evidence: { before, log } });
    await pane.press("undo"); const afterUndo = await awaitAnnRows(pane, count - 1);
    await pane.press("redo"); const afterRedo = await awaitAnnRows(pane, count);
    verdicts.push({ step: `${prefix}create-annotation: undo removes, redo restores`, pass: afterUndo === count - 1 && afterRedo === count, evidence: { count, afterUndo, afterRedo } });
    const bad = await refusal(pane, "create-annotation", { page: "1", object: "bogus", text: "x", x: "1", y: "1", width: "5", height: "5" });
    verdicts.push({ step: `${prefix}create-annotation: invalid kind refused with alert`, pass: bad.alerts.length > 0, evidence: bad });
    const saved = await pane.save(language === "de" ? "create-de.pdf" : "create.pdf");
    const o = oracle("create", saved.path);
    verdicts.push({ step: `${prefix}create-annotation: saved file in pymupdf/pypdf`, pass: o.ok, evidence: { oracle: o.output } });
    const again = await pane.open(saved.path);
    const reopenedRows = await awaitAnnRows(pane, count);
    const reopenedNote = await pane.page.locator(annotationButtons).filter({ hasText: /Rail note/u }).count();
    verdicts.push({ step: `${prefix}create-annotation: reopen shows annotations`, pass: again.notice.includes("file-opened") && reopenedRows === count && reopenedNote === 1, evidence: { notice: again.notice, rows: reopenedRows, reopenedNote } });
  } finally { await pane.context.close(); }
}
async function de(browser: Browser) {
  const pane = await session(browser, "de-DE", "de");
  try {
    await pane.open(fix("ann-doc.pdf"));
    const before = await awaitAnnRows(pane, fixtureFirstPageAnnotations);
    await pane.act("create-annotation", { page: "1", object: "note", text: "Deutsche Notiz", x: "100", y: "500", width: "20", height: "20" });
    const grew = (await awaitAnnRows(pane, before + 1)) - before;
    const labelsDe = await pane.page.locator(annotationButtons).filter({ hasText: /^Anmerkung\s*:\s*Deutsche Notiz/u }).count() === 1;
    verdicts.push({ step: "de-DE: create-annotation adds a localized row", pass: before === fixtureFirstPageAnnotations && grew === 1 && labelsDe, evidence: { before, grew, labelsDe } });
    const bad = await refusal(pane, "create-annotation", { page: "1", object: "bogus", text: "x", x: "1", y: "1", width: "5", height: "5" });
    verdicts.push({ step: "de-DE: refusal notice is German", pass: bad.alerts.some(line => line.startsWith("alert|") && /[a-zäöüß]/.test(line) && !/^alert\|[^|]*\|[A-Z][a-z]+ (is|does|needs|cannot)/.test(line)), evidence: bad });
    const saved = await pane.save("de.pdf");
    const o = oracle("de", saved.path, "present");
    verdicts.push({ step: "de-DE: saved note in pymupdf", pass: o.ok, evidence: { oracle: o.output } });
  } finally { await pane.context.close(); }
}

type Act = [string, Record<string, string>];
const FAULT = /page-edit|refus|fault|failed|unknown|gone|required|invalid/iu;
const fix = (name: string) => join(fixtures, name);
const flowSession = async (browser: Browser, step: string, file: string, acts: Act[], oracleMode: string, invalid: Act[], title: string, mode: "all" | "undo" | "redo") => {
  const pane = await session(browser, step.endsWith("-de") ? "de-DE" : "en-US", `${step}-${mode}`);
  try {
    const opened = await pane.open(fix(file));
    if (!opened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error(`Failed to open ${file}: ${opened.notice}`);
    await wait(pane, 2500);
    const seedActions: { submitted: string; covered: boolean; executeState: string[]; faults: string[] }[] = [];
    for (const [id, args] of acts) {
      const cursor = (await pane.notices()).length;
      const r = await pane.act(id, complete(id, args));
      await wait(pane, 700);
      const faults = (await pane.notices()).slice(cursor).filter(line => FAULT.test(line));
      seedActions.push({ submitted: r.submitted, covered: r.covered, executeState: r.executeState, faults });
      if (mode === "all") verdicts.push({ step: `${title}: ${id} ${JSON.stringify(args).slice(0, 110)} runs without refusal`, pass: faults.length === 0 && !r.covered && r.submitted === "ok" && r.executeState.some(state => state.startsWith("false|") && !state.startsWith("false|true|")), evidence: { faults, notices: r.notices, submitted: r.submitted, executeState: r.executeState } });
    }
    const singleRedo = acts.length === 1 && mode === "redo";
    const seed = singleRedo ? oracle(oracleMode, (await pane.save(`${step}-redo-seed.pdf`)).path, "present") : undefined;
    const undoPresses: string[] = [], redoPresses: string[] = [];
    if (mode !== "all") for (let index = 0; index < acts.length; index++) { undoPresses.push(await pane.press("undo")); await wait(pane, singleRedo ? 2500 : 500); }
    const undone = singleRedo ? oracle(oracleMode, (await pane.save(`${step}-redo-undone.pdf`)).path, "absent") : undefined;
    let redoEligible: boolean | undefined;
    if (singleRedo) {
      const row = pane.page.locator('[id="panel:framework.panel.history/framework.history.redo"]');
      if (await row.count() === 0) await clickUncovered(pane.page, '[id="framework.panel.history"]');
      for (const deadline = Date.now() + 15_000; !(redoEligible = await row.isEnabled().catch(() => false)) && Date.now() < deadline;) await wait(pane, 500);
    }
    if (mode === "redo" && (!singleRedo || redoEligible)) for (let index = 0; index < acts.length; index++) { redoPresses.push(await pane.press("redo")); await wait(pane, singleRedo ? 2500 : 500); }
    await pane.shot(`${step}-${mode}`);
    const saved = await pane.save(`${step}-${mode}.pdf`);
    const state = mode === "undo" ? "absent" : "present";
    const checked = oracle(oracleMode, saved.path, state);
    const label = { all: "saved file shows every edit in pymupdf/pypdf", undo: "undoing every action restores the original in the saved file", redo: "redoing every undone action reapplies it in the saved file" }[mode];
    const singleProof = !singleRedo || seedActions.every(action => action.submitted === "ok" && !action.covered && action.faults.length === 0 && action.executeState.some(state => state.startsWith("false|") && !state.startsWith("false|true|"))) && seed?.ok === true && undoPresses.every(result => result === "ok") && undone?.ok === true && redoEligible === true && redoPresses.length === acts.length && redoPresses.every(result => result === "ok");
    verdicts.push({ step: `${title}: ${label}`, pass: checked.ok && singleProof, evidence: { oracle: checked.output, bytes: saved.bytes.byteLength, ...(singleRedo ? { seedActions, seed: seed?.output, undoPresses, undone: undone?.output, redoEligible, redoPresses, notices: (await pane.notices()).slice(-20) } : {}) } });
    if (mode === "all") {
      const again = await pane.open(saved.path);
      await wait(pane, 2500);
      const body = await pane.text();
      verdicts.push({ step: `${title}: reopening the saved file works`, pass: again.notice.includes("file-opened"), evidence: { notice: again.notice, rows: body.split("\n").filter(l => /^(Annotation|Image|Shading|Text:)/.test(l)).slice(0, 12) } });
      const reopenedSave = await pane.save(`${step}-reopened.pdf`);
      const reopenedCheck = oracle(oracleMode, reopenedSave.path, "present");
      verdicts.push({ step: `${title}: reopened edits survive a second save and independent inspection`, pass: again.notice.includes("file-opened") && reopenedCheck.ok, evidence: { oracle: reopenedCheck.output, bytes: reopenedSave.bytes.byteLength } });
      for (const [id, args] of invalid) {
        const bad = await refusal(pane, id, args);
        verdicts.push({ step: `${title}: ${id} with invalid input is refused (alert, or Execute disabled by the form)`, pass: bad.alerts.some(line => line.startsWith("alert|")) || (bad.executeState.some(state => state.split("|").slice(0, 2).includes("true")) && bad.reason.length > 0), evidence: bad });
      }
    }
    verdicts.push({ step: `${title} (${mode}): no console errors`, pass: pane.faults.filter(f => !/refused: dispatch-failed/.test(f)).length === 0, evidence: { faults: pane.faults.slice(0, 6) } });
  } finally { await pane.context.close(); }
};
const flow = async (browser: Browser, step: string, file: string, acts: Act[], oracleMode: string, invalid: Act[], title: string) => {
  for (const mode of ["all", "undo", "redo"] as const) await flowSession(browser, step, file, acts, oracleMode, invalid, title, mode);
};
async function objpane(browser: Browser, language: "en" | "de" = "en") {
  const german = language === "de";
  const title = german ? "de Object pane" : "Object pane";
  const pane = await session(browser, german ? "de-DE" : "en-US", `objpane-${language}`);
  const width = german ? "Breite" : "Width";
  const height = german ? "Höhe" : "Height";
  const annotation = german ? "Anmerkung" : "Annotation";
  try {
    const opened = await pane.open(fix("ann-doc.pdf"));
    if (!opened.notice.includes("file-opened")) throw new Error(opened.notice);
    await wait(pane, 2500);
    const before = await annRows(pane);
    const changedRows = async (previous: number) => {
      const deadline = Date.now() + 12_000;
      let current = await annRows(pane);
      while (current === previous && Date.now() < deadline) {
        await wait(pane, 150);
        current = await annRows(pane);
      }
      return current;
    };
    const results: Record<string, number> = {};
    let count = before;
    for (const label of german ? ["Notiz hinzufügen", "Hervorhebung hinzufügen", "Unterstreichung hinzufügen", "Durchstreichung hinzufügen", "Wellenlinie hinzufügen", "Freihandlinie hinzufügen"] : ["Add note", "Add highlight", "Add underline", "Add strike-out", "Add squiggly underline", "Add freehand stroke"]) {
      const button = pane.page.getByRole("button", { name: label, exact: true }).first();
      const present = await button.count();
      if (present > 0) await button.click();
      const now = present ? await changedRows(count) : count;
      results[label] = present === 0 ? -1 : now - count;
      count = now;
    }
    const link = pane.page.getByRole("textbox", { name: german ? /^Link hinzufügen/ : /^Add link/ }).first();
    await link.fill("https://example.test/pane");
    await link.press("Enter");
    results["Add link"] = (await changedRows(count)) - count;
    verdicts.push({ step: `${title}: Add note, highlight, underline, strike-out, squiggly, freehand stroke and Add link each add one annotation`, pass: Object.values(results).every(delta => delta === 1), evidence: { results } });
    const row = pane.page.getByRole("button", { name: new RegExp(`^${annotation}: Note body`) }).first();
    await row.click();
    const selectedText = pane.page.locator('[id*="pdf.object"] input[aria-label="Text"]').first();
    await selectedText.waitFor({ state: "visible", timeout: 12_000 }).catch(() => undefined);
    const labels = await pane.page.evaluate(() => [...document.querySelectorAll('[id*="pdf.object"] input')].map(e => e.getAttribute("aria-label") ?? ""));
    const heading = (await pane.text()).includes(german ? "Wählen Sie ein Objekt auf der Seite." : "Select an object on the page.");
    verdicts.push({ step: `${title}: selecting an annotation shows its fields`, pass: !heading && ["Text", "X", "Y", width, height].every(name => labels.some(label => label === name)), evidence: { stillEmptyPrompt: heading, labels } });
    const field = async (name: string, value: string) => { const input = pane.page.locator(`[id*="pdf.object"] input[aria-label="${name}"]`).first(); await input.fill(value); await input.press("Enter"); await wait(pane, 1500); };
    if (!heading) {
      await field("Text", "Pane note");
      await field("X", "120"); await field("Y", "620"); await field(width, "24"); await field(height, "24");
      const colorNames = labels.filter(label => /^(Red|Green|Blue|Rot|Grün|Blau)$/.test(label));
      verdicts.push({ step: `${title}: Text, X/Y/Width/Height commit; the Text layer row shows the new text`, pass: (await pane.text()).includes(`${annotation}: Pane note`), evidence: { colorNames } });
      const borderLabel = labels.find(label => /border|rahmenbreite/i.test(label));
      if (borderLabel) await field(borderLabel, "3");
      for (const name of colorNames.slice(0, 3)) await field(name, /^(Red|Rot)$/.test(name) ? "1" : "0");
    }
    const saved = await pane.save(`objpane-${language}.pdf`);
    const checked = oracle("pane", saved.path, heading ? "buttons" : "present");
    verdicts.push({ step: `${title}: saved file shows the authored annotations and the committed fields`, pass: checked.ok, evidence: { oracle: checked.output } });
    const reopened = await pane.open(saved.path);
    const note = pane.page.getByRole("button", { name: new RegExp(`^${annotation}: Pane note`) }).first();
    await note.waitFor({ state: "visible" });
    const resaved = await pane.save(`objpane-${language}-reopened.pdf`);
    const reopenedCheck = oracle("pane", resaved.path, "present");
    verdicts.push({ step: `${title}: reopened annotation and resaved geometry pass both readers`, pass: reopened.notice.includes("file-opened") && reopenedCheck.ok, evidence: { notice: reopened.notice, oracle: reopenedCheck.output } });
    verdicts.push({ step: `${title} (${language}): no console errors`, pass: pane.faults.length === 0, evidence: { faults: pane.faults.slice(0, 6) } });
  } finally { await pane.context.close(); }
}
const optional = async (browser: Browser) => {
  const pane = await session(browser, "en-US", "optional");
  try {
    await pane.open(fix("ann-doc.pdf"));
    await wait(pane, 2500);
    const r = await pane.act("set-annotation-markup", { page: "1", object: "p0:a0", text: "title", extra: "Only Title" });
    const blocked = r.executeState.some(state => state.split("|").slice(0, 2).includes("true"));
    const saved = await pane.save("optional.pdf");
    const checked = oracle("optional", saved.path, "present");
    verdicts.push({ step: "set-annotation-markup: the form asks only for the numbers the handler needs (title without X)", pass: !blocked && checked.ok, evidence: { blocked, executeState: r.executeState, oracle: checked.output } });
  } finally { await pane.context.close(); }
};
const note = (n: string) => `p0:a${n}`;
const annotActs: Act[] = [
  ["set-annotation", { page: "1", object: note("0"), text: "Edited note", x: "500", y: "640", width: "30", height: "30" }],
  ["set-annotation-markup", { page: "1", object: note("0"), text: "title", extra: "Reviewer Two", x: "-1" }],
  ["set-annotation-markup", { page: "1", object: note("0"), text: "opacity", extra: "", x: "0.5" }],
  ["set-annotation-appearance", { page: "1", object: note("0"), text: "" }],
  ["set-annotation-style", { page: "1", object: note("1"), text: "color", extra: "", x: "0", red: "1", green: "0", blue: "0" }],
  ["set-annotation-style", { page: "1", object: note("1"), text: "name", extra: "hl-1", x: "0", red: "0", green: "0", blue: "0" }],
  ["set-annotation-border", { page: "1", object: note("2"), text: "S", extra: "", x: "4", y: "-1", width: "0" }],
  ["set-annotation-kind", { page: "1", object: note("4"), text: "uri", extra: "https://example.test/kind", x: "0", y: "0", width: "0", height: "0", red: "0", green: "0", blue: "0" }],
  ["delete", { page: "1", object: note("3") }],
];
const annotInvalid: Act[] = [
  ["set-annotation", { page: "1", object: "p0:a99", text: "x", x: "1", y: "1", width: "1", height: "1" }],
  ["set-annotation", { page: "1", object: note("0"), text: "x", x: "1", y: "1", width: "0", height: "0" }],
  ["set-annotation-style", { page: "1", object: "p5:a0", text: "color", red: "1", green: "0", blue: "0" }],
  ["set-annotation-border", { page: "1", object: "p0:a99", text: "S", x: "1" }],
  ["set-annotation-markup", { page: "1", object: note("0"), text: "bogus", extra: "x", x: "0" }],
  ["set-annotation-kind", { page: "1", object: note("0"), text: "bogus", extra: "x", x: "0", y: "0", width: "0", height: "0", red: "0", green: "0", blue: "0" }],
  ["set-annotation-appearance", { page: "1", object: "p3:a0", text: "" }],
  ["delete", { page: "1", object: "p0:a99" }],
];
const formActs: Act[] = [
  ["set-form-field", { object: "city", text: "Bern", extra: "text" }],
  ["set-form-field", { object: "pick", text: "one", extra: "choice" }],
  ["set-form-field", { object: "push", text: "go", extra: "button" }],
  ["fill-form-field", { object: "name", text: "Grace" }],
  ["fill-form-field", { object: "agree", text: "Yes" }],
  ["fill-form-field", { object: "country", text: "DE" }],
  ["set-field-data", { object: "country", text: "options", extra: "CH=Switzerland,DE=Germany,AT=Austria" }],
  ["set-field-data", { object: "name", text: "maxLength", x: "10" }],
  ["set-form-settings", { object: "defaultAppearance", text: "/Helv 12 Tf 0 g" }],
  ["set-form-settings", { object: "quadding", x: "1" }],
  ["set-form-content", { object: "Fm9", text: "", x: "0", y: "0", width: "40", height: "20" }],
];
const formInvalid: Act[] = [
  ["set-form-field", { object: "bad", text: "x", extra: "bogus" }],
  ["fill-form-field", { object: "nonexistent", text: "x" }],
  ["set-field-data", { object: "nonexistent", text: "options", extra: "a=b" }],
  ["set-form-settings", { object: "", text: "x" }],
  ["set-form-content", { object: "", text: "x" }],
];
const resActs: Act[] = [
  ["set-resource-detail", { object: "0", text: "outline.bold", extra: "", x: "1", y: "0", width: "0", height: "0", red: "0", green: "0", blue: "0" }],
  ["set-resource-detail", { object: "fzImg0", text: "image.interpolate", extra: "", x: "1", y: "0", width: "0", height: "0", red: "0", green: "0", blue: "0" }],
  ["set-resource-detail", { object: "helv", text: "font.italicAngle", extra: "", x: "-12", y: "0", width: "0", height: "0", red: "0", green: "0", blue: "0" }],
  ["set-image-mask", { object: "fzImg0", text: "colorKey", extra: "0,0" }],
  ["set-font-metrics", { object: "helv", text: "winAnsi", extra: "500,500", x: "32" }],
  ["set-optional-content", { object: "OCG1", text: "Renamed Layer", x: "0" }],
  ["set-page-extra", { page: "1", object: "group", text: "deviceRgb", x: "1", y: "0" }],
  ["set-page-extra", { page: "1", object: "entry", text: "Yes", extra: "Marker" }],
];
const resInvalid: Act[] = [
  ["set-resource-detail", { object: "99", text: "outline.bold", extra: "", x: "1", y: "0", width: "0", height: "0", red: "0", green: "0", blue: "0" }],
  ["set-resource-detail", { object: "fzImg0", text: "nodot", extra: "", x: "1", y: "0", width: "0", height: "0", red: "0", green: "0", blue: "0" }],
  ["set-image-mask", { object: "missing", text: "colorKey", extra: "0,0" }],
  ["set-font-metrics", { object: "missing", text: "winAnsi" }],
  ["set-optional-content", { object: "", text: "x" }],
  ["set-page-extra", { page: "9", object: "group", text: "deviceRgb" }],
  ["set-font-reference", { object: "helv", text: "bogus", extra: "none" }],
];
const stateActs: Act[] = [
  ["set-graphics-state", { object: "GS0", text: "Multiply", x: "0.5", y: "0.25" }],
  ["set-resource-detail", { object: "GS0", text: "graphics.cap", extra: "", x: "1", y: "0", width: "0", height: "0", red: "0", green: "0", blue: "0" }],
  ["set-pattern", { object: "P0", x: "0", y: "0", width: "20", height: "20" }],
  ["set-color-space", { object: "CS0", text: "deviceRgb" }],
  ["set-properties", { object: "MC0", text: "Lang", extra: "en" }],
  ["set-graphics-state", { object: "GSnew", text: "Screen", x: "0.4", y: "0.6" }],
  ["set-pattern", { object: "Pnew", x: "0", y: "0", width: "12", height: "12" }],
  ["set-color-space", { object: "CSnew", text: "deviceCmyk" }],
  ["set-properties", { object: "MCnew", text: "Lang", extra: "de" }],
];
const stateInvalid: Act[] = [
  ["set-graphics-state", { object: "", text: "Multiply", x: "0.5", y: "0.5" }],
  ["set-pattern", { object: "P0", text: "missingShading" }],
  ["set-color-space", { object: "CS0", text: "bogus" }],
  ["set-properties", { object: "MC0", text: "" }],
];
const glyphActs: Act[] = [["set-glyph", { object: "T3", text: "sq", x: "0", y: "0", width: "600", height: "600" }]];
const glyphInvalid: Act[] = [["set-glyph", { object: "helv", text: "sq" }], ["set-glyph", { object: "T3", text: "" }]];
const meshActs: Act[] = [["set-mesh-reference", { object: "Sh0", text: "10,590,20,750,0,1,0,1,0,1" }]];
const meshInvalid: Act[] = [["set-mesh-reference", { object: "missing", text: "1" }], ["set-mesh-reference", { object: "Sh0", text: "a,b" }]];
const batches: [string, string, Act[], string, Act[], string][] = [
  ["annot", "ann-doc.pdf", annotActs, "annot", annotInvalid, "annotation edits"],
  ["forms", "ann-doc.pdf", formActs, "forms", formInvalid, "form edits"],
  ["res", "res-doc.pdf", resActs, "res", resInvalid, "resource edits"],
  ["state", "res-state.pdf", stateActs, "state", stateInvalid, "state resources"],
  ["glyph", "res-type3.pdf", glyphActs, "glyph", glyphInvalid, "Type3 glyph"],
  ["fontref", "res-font-reference.pdf", [["set-font-reference", { object: "helv", text: "truetype", extra: "pdf:s.stdio.font.truetype:sha256:aceb7945f25f1fd3fa18aedc1ad4bcd34c3fcf3ed04dd6acf2bcb6da5d419845" }]], "font-reference", [], "font program reference"],
  ["mesh", "res-mesh.pdf", meshActs, "mesh", meshInvalid, "mesh reference"],
];
const handlers: Record<string, (browser: Browser) => Promise<void>> = { create, "create-de": browser => create(browser, "de"), de, objpane, "objpane-de": browser => objpane(browser, "de"), optional };
for (const [name, file, acts, oracleMode, invalid, label] of batches) {
  for (const language of ["en", "de"]) {
    const step = language === "en" ? name : `${name}-de`;
    const title = language === "en" ? label : `de ${label}`;
    handlers[step] = browser => flow(browser, step, file, acts, oracleMode, invalid, title);
  }
}
await runSteps(Object.keys(handlers), handlers);

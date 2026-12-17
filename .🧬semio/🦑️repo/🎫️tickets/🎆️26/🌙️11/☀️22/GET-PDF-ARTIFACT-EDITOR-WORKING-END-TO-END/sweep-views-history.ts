import { python } from "./command-python.ts";
import type { Browser } from "playwright";
import { unfoldActionsRail, clickUncovered, consoleVerdict, fixture, fixtures, labels, oracle, out, pdfText, runSteps, session, verdicts } from "./journey-kit.ts";
import { writeFile } from "node:fs/promises";
import { join } from "node:path";
import { resolveManifestActionSets, type ManifestWithActionSets } from "../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🧺️action-sets/🟦️.ts";
import { detailsControlId, detailsControlSelector } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🧪️tests/🎯️artifact-acceptance/🏃️browser/🎯️details/🟦️.ts";

/** 🔭️ Sweep of the page window view actions, undo/redo, history, details, object edits and shell features of the PDF 1.7 pane (port 6260).
 * Usage: `PDF_JOURNEY_OUT=<name> bun sweep-views-history.ts [list|...]` from the repo root. */

const args = (pane: Awaited<ReturnType<typeof session>>) => pane.page.evaluate(() => [...new Set([...document.querySelectorAll('[id*=".arg."]')].map(e => e.id.replace(/^.*(action\.|command\.)/u, "$1")))]);

/** 🔬️ Probe: what each view action exposes and does on the fixture (canvas hash, argument fields, notices). */
async function probeView(browser: Browser) {
  const pane = await session(browser, "en-US", "probe-view");
  const log: unknown[] = [];
  try {
    await pane.open(fixture);
    await pane.page.waitForTimeout(4000);
    log.push({ start: await pane.canvasHash(), pre: await pane.notices() });
    for (const id of (process.env.IDS ?? "zoom-in,zoom-out,fit-page").split(",")) {
      const result = await pane.press(id);
      await pane.page.waitForTimeout(1500);
      log.push({ id, result, args: await args(pane), canvas: await pane.canvasHash(), notices: (await pane.notices()).slice(-2), live: await pane.alerts() });
      await pane.shot(`probe-view-${id}`);
    }
    await writeFile(join(out, "probe-view.json"), JSON.stringify(log, null, 1));
    verdicts.push({ step: "probe-view", pass: true, evidence: {} });
  } finally { await pane.context.close(); }
}

/** 🔍️ Measures the fixture rectangle and the text search overlays on the rendered page. */
async function viewControls(browser: Browser, language: "en" | "de") {
  const tag = `view-${language}`;
  const pane = await session(browser, loc(language), tag);
  const pixels = () => pane.page.locator("canvas").first().evaluate(canvas => {
    const c = canvas as HTMLCanvasElement;
    const { width, height } = c;
    const data = c.getContext("2d")!.getImageData(0, 0, width, height).data;
    let top = height, bottom = -1, yellow = 0, orange = 0, activeY = 0;
    for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) {
      const i = (y * width + x) * 4, r = data[i]!, g = data[i + 1]!, b = data[i + 2]!;
      if (r > 220 && g < 30 && b < 30) { top = Math.min(top, y); bottom = Math.max(bottom, y); }
      if (r > 245 && g > 220 && g < 255 && b > 135 && b < 195) yellow++;
      if (r > 245 && g > 155 && g < 220 && b > 75 && b < 145) { orange++; activeY += y; }
    }
    const rect = c.getBoundingClientRect();
    return { redHeight: bottom < top ? 0 : bottom - top + 1, yellow, activeY: orange ? Math.round(activeY / orange) : -1, cssWidth: rect.width, pixelRatio: height / rect.height };
  });
  try {
    await pane.open(join(fixtures, "content.pdf"));
    const sample = async (id: string, accepts: (v: Awaited<ReturnType<typeof pixels>>) => boolean, args?: Record<string, string>) => {
      const before = await pixels(), startFault = pane.faults.length;
      const changed = (after: typeof before) => accepts(after) && (before.redHeight !== after.redHeight || before.yellow !== after.yellow || before.activeY !== after.activeY);
      if (args === undefined) await pane.press(id); else await pane.act(id, args);
      let v = await pixels();
      for (const deadline = Date.now() + 10_000; !changed(v) && Date.now() < deadline; v = await pixels()) await pane.page.waitForTimeout(250);
      verdicts.push({ step: `${tag}: ${id} changes the rendered page as expected`, pass: changed(v) && pane.faults.length === startFault, evidence: { before, after: v, faults: pane.faults.slice(startFault) } });
      return v;
    };
    await unfoldActionsRail(pane.page);
    let initial = await pixels();
    for (const deadline = Date.now() + 10_000; initial.redHeight < 2 && Date.now() < deadline; initial = await pixels()) await pane.page.waitForTimeout(250);
    if (initial.redHeight < 2) throw new Error("The reference fixture rectangle is missing from the canvas");
    const zoom = await sample("zoom-in", v => v.redHeight > initial.redHeight * 1.1);
    await sample("zoom-out", v => v.redHeight < zoom.redHeight && Math.abs(v.redHeight - initial.redHeight) <= 2);
    await pane.page.setViewportSize({ width: 1600, height: 650 });
    const fit = await sample("fit-page", v => v.redHeight > 20 && v.redHeight < initial.redHeight * 0.8);
    const widthHeight = (v: typeof initial) => initial.redHeight * Math.max(0.05, Math.min(32, Math.max(1, v.cssWidth - 32) / 612)) * v.pixelRatio / initial.pixelRatio;
    const width = await sample("fit-width", v => v.redHeight > fit.redHeight && Math.abs(v.redHeight - widthHeight(v)) <= 2);
    verdicts.push({ step: `${tag}: fit-width matches fixture and viewport geometry`, pass: Math.abs(width.redHeight - widthHeight(width)) <= 2, evidence: { actual: width.redHeight, expected: widthHeight(width), pageWidth: 612, padding: 16, canvasWidth: width.cssWidth, pixelRatio: width.pixelRatio, tolerance: 2 } });
    await pane.page.setViewportSize({ width: 1600, height: 1000 });
    await sample("actual-size", v => Math.abs(v.redHeight - initial.redHeight) <= 2);
    await sample("go-to-page", v => v.redHeight === 0, { page: "2" });
    await sample("go-to-page", v => Math.abs(v.redHeight - initial.redHeight) <= 2, { page: "1" });
    await sample("set-query", v => v.yellow > 10, { text: "C" });
    await sample("toggle-match-case", v => v.yellow === 0);
    await sample("toggle-match-case", v => v.yellow > 10);
    const first = await sample("next-hit", v => v.activeY >= 0);
    await sample("previous-hit", v => v.activeY > first.activeY + 10);
    consoleVerdict(tag, pane);
  } finally { await pane.context.close(); }
}

const check = (path: string, ...checks: string[]) => {
  const run = Bun.spawnSync([...python, join(import.meta.dir, "sweep-views-history-oracle.py"), path, ...checks], { stdout: "pipe", stderr: "pipe" });
  return { ok: run.exitCode === 0, output: `${run.stdout.toString()}${run.stderr.toString()}`.slice(-1500) };
};
const consoleExcept = (label: string, pane: { faults: string[] }, allowed: RegExp) => { const unexpected = pane.faults.filter(fault => !allowed.test(fault)); verdicts.push({ step: `${label}: no console errors beyond the intended refusals`, pass: unexpected.length === 0, evidence: { unexpected, intended: pane.faults.filter(fault => allowed.test(fault)) } }); };
const loc = (language: "en" | "de") => language === "en" ? "en-US" as const : "de-DE" as const;
const saveOrEmpty = (pane: Awaited<ReturnType<typeof session>>, name: string) => pane.save(name).catch(error => ({ pressed: "failed", path: "", suggested: String(error).slice(0, 120), bytes: new Uint8Array() }));
const waitText = async (pane: Awaited<ReturnType<typeof session>>, value: string, present: boolean, ms = 15_000) => { for (const deadline = Date.now() + ms; (await pane.text()).includes(value) !== present && Date.now() < deadline;) await pane.page.waitForTimeout(400); return (await pane.text()).includes(value) === present; };

/** ↩️ Undo and redo through the History rail: edit title and text, undo the text, save and read it back in a third-party reader; then redo and save again. */
async function undoRedo(browser: Browser, language: "en" | "de", via: "rail" | "keys") {
  const pane = await session(browser, loc(language), `undo-${via}-${language}`);
  const tag = `${via}-${language}`;
  try {
    const title = `Undo Title ${tag}`;
    const marker = `Undone ${tag}`;
    const mod = process.platform === "darwin" ? "Meta" : "Control";
    const undo = async () => { if (via === "rail") await pane.press("undo"); else { await pane.page.locator("body").click({ position: { x: 5, y: 500 } }).catch(() => undefined); await pane.page.keyboard.press(`${mod}+z`); } await pane.page.waitForTimeout(2500); };
    const redo = async () => { if (via === "rail") await pane.press("redo"); else await pane.page.keyboard.press(`${mod}+Shift+z`); await pane.page.waitForTimeout(2500); };
    await pane.setTitle(language, title);
    if (via === "rail") { await unfoldActionsRail(pane.page); await pane.page.waitForTimeout(1500); }
    const canvasBase = JSON.stringify(await pane.canvasHash());
    const inserted = await pane.insertText(marker);
    const shownBefore = (await pane.text()).includes(marker);
    const canvasPolled = async (same: boolean) => { for (const deadline = Date.now() + 10_000; (JSON.stringify(await pane.canvasHash()) === canvasBase) !== same && Date.now() < deadline;) await pane.page.waitForTimeout(400); return JSON.stringify(await pane.canvasHash()); };
    const canvasEdited = await canvasPolled(false);
    await undo();
    const goneAfterUndo = await waitText(pane, marker, false);
    const titleAfterUndo = await pane.titleValue(language);
    const canvasUndone = await canvasPolled(true);
    await pane.shot(`${tag}-1-undone`);
    const savedUndone = await saveOrEmpty(pane, `${tag}-undone.pdf`);
    const oracleUndone = savedUndone.bytes.byteLength > 0 ? check(savedUndone.path, `title=${title}`, `lacks=${marker}`) : undefined;
    verdicts.push({ step: `${tag}: undo removes the inserted text; Save keeps the title and lacks the text`, pass: shownBefore && goneAfterUndo && titleAfterUndo === title && oracleUndone?.ok === true, evidence: { canvasBase, inserted, shownBefore, goneAfterUndo, titleAfterUndo, canvasEdited, canvasUndone, oracle: oracleUndone?.output, notices: (await pane.notices()).slice(-3) } });
    await undo();
    await pane.page.waitForTimeout(1000);
    const titleAfterSecondUndo = await pane.titleValue(language);
    await pane.shot(`${tag}-2-title-undone`);
    verdicts.push({ step: `${tag}: a second undo reverts the title edit`, pass: titleAfterSecondUndo !== title, evidence: { titleAfterSecondUndo, notices: (await pane.notices()).slice(-3) } });
    await redo();
    const titleAfterRedo = await pane.titleValue(language);
    await redo();
    const backAfterRedo = await waitText(pane, marker, true);
    await pane.shot(`${tag}-3-redone`);
    const savedRedone = await saveOrEmpty(pane, `${tag}-redone.pdf`);
    const oracleRedone = savedRedone.bytes.byteLength > 0 ? check(savedRedone.path, `title=${title}`, `has=${marker}`) : undefined;
    verdicts.push({ step: `${tag}: redo reapplies the title and the text; Save has both`, pass: titleAfterRedo === title && backAfterRedo && oracleRedone?.ok === true, evidence: { titleAfterRedo, backAfterRedo, oracle: oracleRedone?.output } });
    if (savedRedone.bytes.byteLength > 0) {
      const again = await pane.open(savedRedone.path);
      await pane.page.waitForTimeout(2000);
      verdicts.push({ step: `${tag}: reopen of the redone file shows title and text`, pass: (await pane.titleValue(language)) === title && (await pane.text()).includes(marker), evidence: { notice: again.notice } });
    }
    consoleVerdict(`${tag} undo redo`, pane);
  } finally { await pane.context.close(); }
}

/** 🚫️ Failure paths: undo and redo with an empty history, go-to-page 0 and 99 on the two-page fixture. */
async function failures(browser: Browser, language: "en" | "de") {
  const pane = await session(browser, loc(language), `fail-${language}`);
  try {
    await pane.page.waitForTimeout(2000);
    const before = await pane.text();
    const undoEmpty = await pane.press("undo");
    await pane.page.waitForTimeout(1500);
    const redoEmpty = await pane.press("redo");
    await pane.page.waitForTimeout(1500);
    await pane.shot(`fail-${language}-1-empty-history`);
    verdicts.push({ step: `${language}: undo and redo with an empty history leave the document alone without console errors`, pass: (await pane.titleValue(language)) === "" && (await pane.notices()).length === 0 && pane.faults.length === 0, evidence: { undoEmpty, redoEmpty, notices: await pane.notices(), alerts: await pane.alerts(), faults: pane.faults.slice(0, 5), unchanged: (await pane.text()) === before } });
    await pane.open(fixture);
    await pane.page.waitForTimeout(3000);
    const attempts: { value: string; notice: { role: string | null; live: string | null; text: string } | null }[] = [];
    for (const value of ["0", "99"]) {
      await pane.act("go-to-page", { page: value });
      const notice = await pane.noticeWithCode("stdio.pdf.page-number-out-of-range", language === "en" ? new RegExp(`^Page ${value} does not exist\\. Enter a page number from 1 to 2\\.$`, "u") : new RegExp(`^Seite ${value} existiert nicht\\. Geben Sie eine Seitenzahl von 1 bis 2 ein\\.$`, "u"));
      attempts.push({ value, notice });
      await pane.shot(`fail-${language}-go-${value}`);
    }
    verdicts.push({ step: `${language}: go-to-page 0 and 99 are refused with a localized announced notice`, pass: attempts.every(attempt => attempt.notice !== null && attempt.notice.role === "alert" && attempt.notice.live === "assertive"), evidence: { attempts } });
    const emptyUnchanged = (await pane.text()) !== "";
    consoleExcept(`${language} failures`, pane, /^warning: input #\d+ go-to-page refused: dispatch-failed \(user[^)]*\) — stdio\.pdf\.page-number-out-of-range$/u);
  } finally { await pane.context.close(); }
}

const historyInventory = (pane: Awaited<ReturnType<typeof session>>) => pane.page.evaluate(() => [...document.querySelectorAll("[id]")].filter(element => /framework\.history|framework\.panel\.history|ui\.dialog|shell\.dialog/u.test(element.id) && (element as HTMLElement).offsetParent !== null).map(element => `${element.tagName.toLowerCase()}|${element.id.slice(-80)}|${(element.getAttribute("aria-label") ?? element.textContent ?? "").replace(/\s+/gu, " ").trim().slice(0, 70)}|${(element as HTMLButtonElement).disabled ?? ""}`));
const history = async (pane: Awaited<ReturnType<typeof session>>) => { const { raiseHistory } = await import(join(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🟦️.ts")); const raised = await raiseHistory(pane.page); await pane.page.waitForTimeout(2000); return raised; };

/** 🔬️ Probe: the History panel after three edits; dumps its ids. */
async function probeHistory(browser: Browser) {
  const pane = await session(browser, "en-US", "probe-history");
  try {
    await pane.setTitle("en", "History Title");
    await pane.insertText("History One");
    await pane.insertText("History Two");
    await history(pane);
    await writeFile(join(out, "probe-history.txt"), (await historyInventory(pane)).join("\n"));
    await pane.shot("probe-history");
    verdicts.push({ step: "probe-history", pass: true, evidence: {} });
  } finally { await pane.context.close(); }
}

/** 🔬️ Probe: the history rail verbs and row actions after edits; dumps what each does. */
async function probeHistory2(browser: Browser) {
  const pane = await session(browser, "en-US", "probe-history2");
  const log: unknown[] = [];
  try {
    await pane.setTitle("en", "History Title");
    await pane.insertText("History One");
    await history(pane);
    const snap = async (label: string, extra: Record<string, unknown> = {}) => { log.push({ label, ...extra, args: await args(pane), notices: (await pane.notices()).slice(-3), alerts: await pane.alerts(), inv: (await historyInventory(pane)).filter(line => /entry|alternative|checkpoint|checkin|dialog/iu.test(line)).map(line => line.slice(-120)) }); await pane.shot(`probe-history2-${label}`); };
    await snap("start");
    for (const id of ["commit-checkpoint", "create-alternative", "switch-alternative", "checkout-checkpoint"]) {
      const camel = id.replace(/-(\w)/gu, (_, letter: string) => letter.toUpperCase());
      const pressed = await pane.press(camel);
      await pane.page.waitForTimeout(2000);
      await snap(id, { pressed });
    }
    const row = await pane.page.evaluate(() => { const element = [...document.querySelectorAll('[id*="framework.history.entry."]')].find(candidate => /Insert Text/u.test(candidate.textContent ?? "")); return element?.id ?? null; });
    if (row !== null) {
      await pane.page.locator(`[id="${row}"]`).hover({ timeout: 3000 }).catch(() => undefined);
      await pane.page.waitForTimeout(800);
      log.push({ label: "row", row, buttons: await pane.page.evaluate(id => [...(document.getElementById(id)?.querySelectorAll('button,[role="button"],[data-slot="action"]') ?? [])].map(element => `${element.id.slice(-60)}|${element.getAttribute("aria-label") ?? element.textContent}|${(element as HTMLButtonElement).disabled}`), row) });
      await pane.shot("probe-history2-row");
    }
    await writeFile(join(out, "probe-history2.json"), JSON.stringify(log, null, 1));
    verdicts.push({ step: "probe-history2", pass: true, evidence: {} });
  } finally { await pane.context.close(); }
}

/** 🔬️ Probe: the History panel's row DOM, row actions and mutation rows after expanding an entry. */
async function probeHistory3(browser: Browser) {
  const pane = await session(browser, "en-US", "probe-history3");
  const log: unknown[] = [];
  try {
    await pane.setTitle("en", "History Title");
    await pane.insertText("History One");
    await history(pane);
    const rowId = await pane.page.evaluate(() => [...document.querySelectorAll('[id*="framework.history.entry."]')].find(element => /Insert Text/u.test(element.textContent ?? ""))?.id ?? null);
    log.push({ rowId });
    const row = pane.page.locator(`[id="${rowId}"]`).first();
    log.push({ html: (await row.evaluate(element => element.outerHTML)).slice(0, 2500) });
    await row.hover({ timeout: 3000 }).catch(() => undefined);
    await pane.page.waitForTimeout(600);
    log.push({ hoverButtons: await row.evaluate(element => [...element.querySelectorAll("button,[role=button]")].map(button => `${button.id.slice(-60)}|${button.getAttribute("aria-label")}|${button.getAttribute("title")}|${(button.textContent ?? "").trim()}`)) });
    await row.locator("button").first().click({ force: true, timeout: 3000 }).catch(error => log.push({ clickError: String(error).slice(0, 200) }));
    await pane.page.waitForTimeout(1500);
    log.push({ inv: (await historyInventory(pane)).map(line => line.slice(-150)) });
    await pane.shot("probe-history3");
    await writeFile(join(out, "probe-history3.json"), JSON.stringify(log, null, 1));
    verdicts.push({ step: "probe-history3", pass: true, evidence: {} });
  } finally { await pane.context.close(); }
}

const rowButton = async (pane: Awaited<ReturnType<typeof session>>, rowPattern: RegExp, name: RegExp, rowText = /./u) => {
  const id = await pane.page.evaluate(({ pattern, text }) => [...document.querySelectorAll("[id]")].find(element => new RegExp(pattern).test(element.id) && new RegExp(text).test(element.textContent ?? "") && (element as HTMLElement).offsetParent !== null)?.id ?? null, { pattern: rowPattern.source, text: rowText.source });
  if (id === null) return `no row ${rowPattern}`;
  const buttons = pane.page.locator(`[id="${id}"] button, [id="${id}"] [role="button"]`);
  for (let index = 0; index < await buttons.count(); index++) {
    const label = ((await buttons.nth(index).getAttribute("aria-label")) ?? (await buttons.nth(index).textContent()) ?? "").trim();
    if (name.test(label)) { await buttons.nth(index).click({ force: true, timeout: 4000 }); return `clicked ${label}`; }
  }
  return `no button ${name} in ${id}: ${await buttons.evaluateAll(list => list.map(button => `${button.getAttribute("aria-label")}|${button.textContent}`).join(";"))}`;
};

/** 🔬️ Probe: the history-edit flow reachable from a mutation row. */
async function probeHistory4(browser: Browser) {
  const pane = await session(browser, "en-US", "probe-history4");
  const log: unknown[] = [];
  try {
    await pane.setTitle("en", "History Title");
    await pane.insertText("History One");
    await history(pane);
    const rowId = await pane.page.evaluate(() => [...document.querySelectorAll('[id*="framework.history.entry."]')].find(element => /Insert Text/u.test(element.textContent ?? ""))?.id ?? null);
    await pane.page.locator(`[id="${rowId}"]`).first().locator("button").first().click({ force: true, timeout: 3000 });
    await pane.page.waitForTimeout(1500);
    log.push({ step: "expanded", buttons: await pane.page.evaluate(() => [...document.querySelectorAll('[id*="framework.history.mutation."] button, [id*="framework.history.mutation."] [role=button]')].map(button => `${button.id.slice(-70)}|${button.getAttribute("aria-label")}|${(button.textContent ?? "").trim()}`)) });
    const snap = async (label: string) => { log.push({ label, notices: (await pane.notices()).slice(-3), alerts: await pane.alerts(), inv: (await historyInventory(pane)).map(line => line.slice(-130)).filter(line => !/Activate Window/u.test(line)) }); await pane.shot(`probe-history4-${label}`); };
    log.push({ edit: await rowButton(pane, /framework\.history\.mutation\.[^/]*#1$/u, /^Edit/u) });
    await pane.page.waitForTimeout(2500);
    await snap("after-edit");
    await writeFile(join(out, "probe-history4.json"), JSON.stringify(log, null, 1));
    verdicts.push({ step: "probe-history4", pass: true, evidence: {} });
  } finally { await pane.context.close(); }
}

const pressId = async (pane: Awaited<ReturnType<typeof session>>, suffix: string) => clickUncovered(pane.page, `[id$="${suffix}"]`);

/** 🔎️ Checks every public app and window action and command schema in the descriptor served to the browser. */
async function pdfHistorySelectionSchemas(pane: Awaited<ReturnType<typeof session>>) {
  type Action = NonNullable<ManifestWithActionSets["apps"][number]["actions"]>[number];
  type App = ManifestWithActionSets["apps"][number] & { commands?: readonly Action[]; modes?: readonly { id: string; commands?: readonly Action[] }[]; windowKinds: readonly { id: string; actions: readonly Action[] }[] };
  type Manifest = Omit<ManifestWithActionSets, "apps"> & { pluginId: string; apps: readonly App[] };
  const response = await pane.page.request.get(new URL("/🔌️plugin-modules/📘️stdio-pdf/🔣️.json", pane.page.url()).href);
  if (!response.ok()) throw new Error(`PDF descriptor request returned ${response.status()}`);
  const { manifest } = await response.json() as { manifest: Manifest };
  if (manifest.pluginId !== "stdio-pdf") throw new Error(`Unexpected PDF descriptor ${manifest.pluginId}`);
  const { apps } = resolveManifestActionSets(manifest);
  const eligible = (value: unknown): boolean => {
    if (value === null || typeof value !== "object") return false;
    const schema = value as { kind?: unknown; domain?: unknown };
    return schema.kind === "reference" && typeof schema.domain === "string" && schema.domain.length > 0
      || Object.values(value).some(eligible);
  };
  const rosters = apps.flatMap(app => [
    { owner: app.id, actions: app.actions ?? [] },
    { owner: `${app.id}/commands`, actions: app.commands ?? [] },
    ...(app.modes ?? []).map(mode => ({ owner: `${app.id}/mode/${mode.id}`, actions: mode.commands ?? [] })),
    ...app.windowKinds.map(window => ({ owner: `${app.id}/${window.id}`, actions: window.actions })),
  ]);
  const actionRows = rosters.flatMap(({ owner, actions }) => actions.map(action => ({ owner, action })));
  const references = actionRows.flatMap(({ owner, action }) => action.args.filter(arg => eligible(arg.schema)).map(arg => `${owner}/${action.id}/${arg.id}`));
  const editor = apps.find(app => app.id === "s.stdio.pdf@1.7/*#editor");
  const objectActions = [...(editor?.actions ?? []), ...(editor?.commands ?? [])].filter(action => /^(set-text|move|delete|set-annotation)$/u.test(action.id)).map(action => ({
    id: action.id,
    page: action.args.find(arg => arg.id === "page")?.schema.kind,
    object: action.args.find(arg => arg.id === "object")?.schema.kind,
  }));
  return { apps: apps.length, rosters: rosters.length, actions: actionRows.length, references, objectActions,
    hasObjectWindow: Boolean(editor?.windowKinds.some(window => window.id === "pdf.object")) };
}

/** ✏️ Rewrites the destination page of a positioned text mutation on an opened two-page PDF. */
async function historyEdit(browser: Browser, language: "en" | "de") {
  const tag = `hedit-${language}`;
  const pane = await session(browser, loc(language), tag);
  const evidence: Record<string, unknown> = {};
  const marker = "Positioned History Text";
  const pageContent = /Set page 0 content|(?:Seite 0.*Inhalt|Inhalt.*Seite 0)/iu;
  const assertPage = (path: string, page: number) => check(path, "pages=2", "title=Original Title", "info=Author:Original Author",
    `pagehas=${page}:${marker}`, `pagelacks=${1 - page}:${marker}`, `position=${page}:72,700:${marker}`);
  try {
    const opened = await pane.open(fixture);
    const inserted = await pane.insertText(marker, "1");
    const authored = await pane.save(`${tag}-before.pdf`);
    const baseline = assertPage(authored.path, 0);
    Object.assign(evidence, { opened, inserted, baseline });
    verdicts.push({ step: `${tag}: inserted text is positioned on the first page of the opened PDF`,
      pass: opened.notice.startsWith("shell.documentTransfer.file-opened|") && baseline.ok, evidence: { opened, baseline } });
    await history(pane);
    const row = pane.page.locator('[id*="framework.history.entry."]')
      .filter({ hasText: /Insert Text|Text einfügen|Set page 0 content|Seite 0/u }).first();
    await row.locator("button").first().click({ timeout: 20_000 });
    const mutation = pane.page.locator('[id*="framework.history.mutation."]').filter({ hasText: pageContent }).first();
    evidence.mutation = await mutation.textContent({ timeout: 15_000 });
    await mutation.getByRole("button", { name: /^(Edit|Bearbeiten)$/u }).click();
    const indexInput = pane.page.locator('input[id$="framework.history.editor.input.index"]').first();
    const originalIndex = await indexInput.inputValue({ timeout: 20_000 });
    evidence.originalIndex = originalIndex;
    const numericPage = await indexInput.evaluate(input => ({ type: input.getAttribute("type"), inputMode: input.getAttribute("inputmode") }));
    const selectionControls = await pane.page.locator(`[id*="framework.history.editor.input."][id$=".useSelection"]`).count();
    const schemas = await pdfHistorySelectionSchemas(pane);
    Object.assign(evidence, { numericPage, selectionControls, schemas });
    verdicts.push({ step: `${tag}: PDF action schemas have no selection reference and the history page key is numeric`,
      pass: schemas.apps > 0 && schemas.actions > 0 && schemas.references.length === 0 && schemas.hasObjectWindow
        && schemas.objectActions.length === 4 && schemas.objectActions.every(action => action.page === "number" && action.object === "string")
        && originalIndex === "0" && (numericPage.type === "number" || ["numeric", "decimal"].includes(numericPage.inputMode ?? "")) && selectionControls === 0,
      evidence: { originalIndex, numericPage, selectionControls, schemas } });
    verdicts.push({ step: `${tag}: opens the first-page content mutation editor`, pass: originalIndex === "0", evidence: { originalIndex } });
    await indexInput.fill("1");
    await indexInput.press("Tab");
    const accept = pane.page.locator('[id="ui.timeTravel.accept"]:enabled');
    await accept.waitFor({ state: "visible", timeout: 20_000 });
    const changedIndex = await indexInput.inputValue();
    evidence.changedIndex = changedIndex;
    verdicts.push({ step: `${tag}: sets the content destination to the second page`, pass: originalIndex === "0" && changedIndex === "1", evidence: { originalIndex, changedIndex } });
    await accept.click();
    const finalize = pane.page.getByRole("button", { name: /^(Finalize|Abschließen|Verlaufsbearbeitung abschließen)/u }).last();
    await finalize.click({ timeout: 25_000 });
    const submit = pane.page.locator('[id="ui.dialog.submit"]');
    const downloadAttempts: string[] = [];
    const trackDownload = (download: { suggestedFilename(): string }) => { downloadAttempts.push(download.suggestedFilename()); };
    pane.page.on("download", trackDownload);
    try {
      const unavailable = await pane.page.waitForFunction(() => {
        const save = document.querySelector<HTMLElement>('[id^="command."][id$=".saveArtifactFile"]:not([id^="command.category."])');
        const description = save?.querySelector('[aria-disabled="true"][aria-description]')?.getAttribute("aria-description");
        return document.querySelector("[data-semio-time-travel]") && save
          && save.tagName !== "BUTTON" && !save.querySelector("button") && description ? description : false;
      }, undefined, { timeout: 20_000 }).then(handle => handle.jsonValue());
      await pane.press("saveArtifactFile").catch(() => undefined);
      await submit.click({ timeout: 20_000 });
      const observed = { unavailable, downloads: [...downloadAttempts] };
      evidence.saveDuringFinalize = observed;
      verdicts.push({ step: `${tag}: Save during Finalize is unavailable with a localized reason and creates no download`,
        pass: typeof unavailable === "string" && (language === "en" ? /Finish the history edit/u : /Schließe die Verlaufsbearbeitung/u).test(unavailable) && downloadAttempts.length === 0,
        evidence: observed });
      const finalized = await pane.page.waitForFunction(() => {
        const band = document.querySelector("[data-semio-time-travel]");
        if (!band) return { complete: true };
        const fault = band.querySelector("[data-semio-time-travel-fault]");
        return fault ? { complete: false, fault: fault.getAttribute("data-semio-time-travel-fault"), message: fault.textContent } : false;
      }, undefined, { timeout: 60_000 }).then(handle => handle.jsonValue());
      evidence.finalized = finalized;
      if (!finalized || !finalized.complete) throw new Error(`History publication refused: ${JSON.stringify(finalized)}`);
      if (downloadAttempts.length > 0) throw new Error("Save downloaded a file before history finalization completed");
    } finally {
      pane.page.off("download", trackDownload);
    }
    const saved = await pane.save(`${tag}.pdf`);
    const savedResult = assertPage(saved.path, 1);
    Object.assign(evidence, { savedResult, savedBytes: saved.bytes.byteLength });
    const reopened = await pane.open(saved.path);
    evidence.reopened = reopened;
    const reopenResult = reopened.notice.startsWith("shell.documentTransfer.file-opened|")
      ? await pane.save(`${tag}-reopen.pdf`).then(file => assertPage(file.path, 1)) : undefined;
    evidence.reopenResult = reopenResult;
    verdicts.push({ step: `${tag}: accepts, finalizes to a new alternative, and saves and reopens the second-page content`,
      pass: baseline.ok && savedResult.ok && reopenResult?.ok === true, evidence });
    consoleVerdict(tag, pane);
  } finally {
    await writeFile(join(out, `${tag}.json`), JSON.stringify({ ...evidence, notices: await pane.notices(), faults: pane.faults }, null, 1));
    await pane.shot(`${tag}-final`).catch(() => undefined);
    await pane.context.close();
  }
}

/** ⏯️ Cancels an in-flight review and replays its retained draft through the history band. */
async function historyCancelRerun(browser: Browser, language: "en" | "de") {
  const tag = `history-replay-${language}`;
  const pane = await session(browser, loc(language), tag);
  const evidence: Record<string, unknown> = {};
  const first = "History Replay Original";
  const second = "History Replay Revised";
  const marker = "Downstream Replay Witness";
  const band = pane.page.locator(`[data-semio-time-travel]`);
  const control = (id: string) => band.locator(`[data-semio-time-travel-control="${id}"]:enabled:not([aria-disabled="true"])`);
  const title = pane.page.getByRole("textbox", { name: labels[language].title, exact: true }).first();
  const awaitTitle = async (expected: string) => {
    const deadline = Date.now() + 20_000;
    let value = await title.inputValue();
    while (value !== expected && Date.now() < deadline) {
      await pane.page.waitForTimeout(200);
      value = await title.inputValue();
    }
    return value;
  };
  const projection = () => band.evaluate(node => ({
    stage: node.getAttribute("data-semio-time-travel"),
    generation: node.getAttribute("data-time-travel-generation"),
    review: node.querySelector("[data-semio-time-travel-review]")?.getAttribute("data-semio-time-travel-review"),
    fault: node.querySelector("[data-semio-time-travel-fault]")?.getAttribute("data-semio-time-travel-fault"),
    accepted: node.querySelector("[data-semio-time-travel-accepted]")?.textContent,
  }));
  try {
    await pane.setTitle(language, first);
    for (let index = 1; index <= 4; index++) await pane.insertText(`${marker} ${index}`);
    await history(pane);
    const entry = pane.page.locator(`[id*="framework.history.entry."]`).filter({ hasText: /Set document info|Dokumentinfo/u }).first();
    await entry.locator("button").first().click({ timeout: 20_000 });
    const mutation = pane.page.locator(`[id*="framework.history.mutation."]`).filter({ hasText: /Set document info|Dokumentinfo/u }).first();
    await mutation.getByRole("button", { name: /^(Edit|Bearbeiten)$/u }).click({ timeout: 20_000 });
    const field = pane.page.locator(`input[id$="framework.history.editor.input.info.title"]`).first();
    const initial = await field.inputValue({ timeout: 20_000 });
    if (initial !== first) throw new Error(`Wrong history draft: ${initial}`);
    await field.fill(second);
    await field.press("Tab");
    const cancel = control("cancelReplay");
    const [running] = await Promise.all([
      pane.page.evaluate(() => new Promise<{ stage: string; generation: string | null }>((resolve, reject) => {
        const observer = new MutationObserver(() => {
          const runningBand = document.querySelector(`[data-semio-time-travel="replaying"]`);
          const button = runningBand?.querySelector<HTMLButtonElement>(`button[data-semio-time-travel-control="cancelReplay"]:enabled:not([aria-disabled="true"])`);
          if (!button?.getClientRects().length) return;
          observer.disconnect();
          clearTimeout(timeout);
          button.click();
          resolve({ stage: "replaying", generation: runningBand?.getAttribute("data-time-travel-generation") ?? null });
        });
        const timeout = setTimeout(() => {
          observer.disconnect();
          reject(new Error("The history replay never offered an enabled Cancel Replay control"));
        }, 20_000);
        observer.observe(document.body, { attributes: true, childList: true, subtree: true });
      })),
      control("accept").click({ timeout: 20_000 }),
    ]);
    evidence.running = running;
    const rerun = control("rerun");
    await rerun.waitFor({ state: "visible", timeout: 20_000 });
    const cancelled = await projection();
    const finalizeWhileCancelled = await control("finalize").isVisible();
    Object.assign(evidence, { cancelled, finalizeWhileCancelled });
    verdicts.push({ step: `${tag}: Cancel Replay leaves the accepted draft awaiting replay`,
      pass: running.stage === "replaying" && cancelled.stage === "reviewing" && cancelled.review === "needsReplay"
        && cancelled.fault === "timeTravel.cancelled" && cancelled.generation === running.generation
        && Boolean(cancelled.accepted) && !finalizeWhileCancelled && !await cancel.isVisible(),
      evidence: { running, cancelled, finalizeWhileCancelled } });
    await rerun.click();
    await band.locator(`[data-semio-time-travel-review="ready"]`).waitFor({ state: "visible", timeout: 60_000 });
    const ready = await projection();
    const revised = await awaitTitle(second);
    const downstream = await waitText(pane, `${marker} 4`, true);
    const finalizeEnabled = await control("finalize").isVisible();
    Object.assign(evidence, { ready, revised, downstream, finalizeEnabled });
    verdicts.push({ step: `${tag}: Replay Again applies the retained draft and keeps the later page content`,
      pass: ready.stage === "reviewing" && ready.review === "ready" && !ready.fault && ready.accepted === cancelled.accepted && ready.generation !== cancelled.generation
        && revised === second && downstream && finalizeEnabled, evidence: { ready, revised, downstream, finalizeEnabled } });
    await control("exit").click();
    await band.waitFor({ state: "hidden", timeout: 25_000 });
    const restored = await awaitTitle(first);
    if (restored !== first) throw new Error(`Exiting replay review should restore ${first}, saw ${restored}`);
    evidence.restored = restored;
  } finally {
    await writeFile(join(out, `${tag}.json`), JSON.stringify({ ...evidence, notices: await pane.notices(), faults: pane.faults }, null, 1));
    await pane.shot(`${tag}-final`).catch(() => undefined);
    await pane.context.close();
  }
}

/** 🔬️ Probe: Edit on the single-mutation entry of a title edit (new document). */
async function probeSingle(browser: Browser, openFixture = Boolean(process.env.SINGLE_OPEN)) {
  const tag = openFixture ? "history-opened" : "probe-single";
  const pane = await session(browser, "en-US", tag);
  const log: unknown[] = [];
  try {
    const opened = openFixture ? await pane.open(fixture) : undefined;
    if (opened) { log.push({ opened }); await pane.page.waitForTimeout(3000); }
    const title = "Single Title";
    await pane.setTitle("en", title);
    await history(pane);
    let rowId: string | null = null;
    for (const deadline = Date.now() + 15_000; rowId === null && Date.now() < deadline; await pane.page.waitForTimeout(500)) rowId = await pane.page.evaluate(() => [...document.querySelectorAll('[id*="framework.history.entry."]')].find(element => /Set document info/u.test(element.textContent ?? ""))?.id ?? null);
    await pane.page.locator(`[id="${rowId}"]`).first().locator("button").first().click({ force: true, timeout: 5000 });
    await pane.page.locator('[id*="framework.history.mutation."]').first().waitFor({ state: "attached", timeout: 10_000 });
    log.push({ rows: await pane.page.evaluate(() => [...document.querySelectorAll('[id*="framework.history.mutation."]')].map(element => `${element.id.slice(-50)}|${(element.textContent ?? "").slice(0, 40)}`)) });
    log.push({ edit: await rowButton(pane, /framework\.history\.mutation\./u, /^Edit/u) });
    const editor = pane.page.locator('[id$="framework.history.editor.accept"]');
    const editorOpened = await editor.waitFor({ state: "attached", timeout: 15_000 }).then(() => true, () => false);
    const titleInputs = await pane.page.locator('input[id*="framework.history.editor.input"]').evaluateAll(inputs => inputs.map(input => (input as HTMLInputElement).value));
    const notices = await pane.notices();
    log.push({ notices, editorOpened, titleInputs });
    await writeFile(join(out, `${tag}.json`), JSON.stringify(log, null, 1));
    verdicts.push({ step: `${tag}: history opens the title edit`, pass: editorOpened && titleInputs.includes(title) && (!openFixture || opened?.notice.startsWith("shell.documentTransfer.file-opened|") === true), evidence: { opened, notices, editorOpened, titleInputs } });
  } finally { await pane.context.close(); }
}

/** 🪣️ Confirms the command filter switches the history rows between mutation and nonmutation commands. */
async function historyFilter(browser: Browser, language: "en" | "de") {
  const tag = `history-filter-${language}`;
  const pane = await session(browser, loc(language), tag);
  const evidence: Record<string, unknown> = {};
  try {
    await pane.setTitle(language, "History Filter Title");
    await history(pane);
    const entries = () => pane.page.locator('[id*="framework.history.entry."]').evaluateAll(rows => rows
      .filter(row => /framework\.history\.entry\.\d+$/u.test(row.id))
      .map(row => ({ id: row.id, label: (row.textContent ?? "").trim() })));
    const filter = pane.page.locator('[id$="framework.history.filter.control"]').first();
    await filter.waitFor({ state: "visible", timeout: 15_000 });
    const labels = language === "en"
      ? { all: "All", onlyMutations: "Only Mutations", withoutMutations: "Without Mutations" }
      : { all: "Alle", onlyMutations: "Nur Mutationen", withoutMutations: "Ohne Mutationen" };
    const select = async (value: keyof typeof labels) => {
      if (await filter.evaluate(element => element.tagName) === "SELECT") {
        await filter.selectOption(value);
      } else {
        await filter.click();
        await pane.page.getByRole("option", { name: labels[value], exact: true }).click();
      }
    };
    const all = await entries();
    evidence.all = all;
    const title = all.find(row => /Set document info|Dokumentinfo/u.test(row.label));
    if (!title) throw new Error("the title command did not enter history");
    const observed = async (accept: (rows: typeof all) => boolean) => {
      let rows = await entries();
      for (const deadline = Date.now() + 15_000; !accept(rows) && Date.now() < deadline;) {
        await pane.page.waitForTimeout(300);
        rows = await entries();
      }
      return rows;
    };
    const has = (rows: typeof all, id: string) => rows.some(row => row.id === id);
    await select("onlyMutations");
    const only = await observed(rows => has(rows, title.id) && all.some(row => !has(rows, row.id)));
    const nonmutation = all.find(row => !has(only, row.id));
    Object.assign(evidence, { only, nonmutation });
    await select("withoutMutations");
    const without = await observed(rows => !has(rows, title.id) && nonmutation !== undefined && has(rows, nonmutation.id));
    evidence.without = without;
    await select("all");
    const restored = await observed(rows => has(rows, title.id) && nonmutation !== undefined && has(rows, nonmutation.id));
    evidence.restored = restored;
    verdicts.push({
      step: `${tag}: mutation and nonmutation filters show different command rows, and All restores both`,
      pass: has(only, title.id) && nonmutation !== undefined && !has(only, nonmutation.id)
        && !has(without, title.id) && has(without, nonmutation.id)
        && has(restored, title.id) && has(restored, nonmutation.id),
      evidence,
    });
  } finally {
    await writeFile(join(out, `${tag}.json`), JSON.stringify({ ...evidence, notices: await pane.notices() }, null, 1));
    await pane.context.close();
  }
}

/** 🔁️ Verifies a withdrawn title disappears in review and returns after Restore and Exit. */
async function historyWithdrawRestore(browser: Browser, language: "en" | "de", verifyDiscardBand = false) {
  const tag = `history-withdraw-${language}`;
  const pane = await session(browser, loc(language), tag);
  const evidence: Record<string, unknown> = {};
  try {
    const title = "History Withdrawal Title";
    const titleField = pane.page.getByRole("textbox", { name: labels[language].title, exact: true }).first();
    await titleField.waitFor({ state: "visible", timeout: 30_000 });
    const original = await titleField.inputValue();
    evidence.original = original;
    await pane.setTitle(language, title);
    await history(pane);
    const command = pane.page.locator('[id*="framework.history.entry."]').filter({ hasText: /Set document info|Dokumentinfo/u }).first();
    await command.locator("button").first().click();
    const operation = pane.page.locator('[id*="framework.history.mutation."]').filter({ hasText: /Set document info|Dokumentinfo/u }).first();
    const withdraw = operation.getByRole("button", { name: /^(Withdraw|Zurückziehen)$/u });
    const restore = operation.getByRole("button", { name: /^(Restore|Wiederherstellen)$/u });
    const exit = pane.page.locator('[id="ui.timeTravel.exit"]');
    const accept = pane.page.locator('[id="ui.timeTravel.accept"]');
    const waitTitle = async (value: string) => {
      let actual: string | undefined;
      for (const deadline = Date.now() + 25_000; actual !== value && Date.now() < deadline;) {
        actual = await titleField.inputValue({ timeout: 750 }).catch(() => undefined);
        if (actual !== value) await pane.page.waitForTimeout(300);
      }
      return actual;
    };
    const withdrawAndAccept = async () => {
      await withdraw.click({ timeout: 15_000 });
      await accept.click({ timeout: 20_000 });
      await restore.waitFor({ state: "visible", timeout: 25_000 });
      return waitTitle(original);
    };
    const authored = await waitTitle(title);
    evidence.authored = authored;
    const withdrawn = await withdrawAndAccept();
    evidence.withdrawn = withdrawn;
    await restore.click();
    const restored = await waitTitle(title);
    evidence.restored = restored;
    await exit.waitFor({ state: "hidden", timeout: 20_000 });
    const withdrawnAgain = await withdrawAndAccept();
    evidence.withdrawnAgain = withdrawnAgain;
    await exit.click();
    const afterExit = await waitTitle(title);
    evidence.afterExit = afterExit;
    await exit.waitFor({ state: "hidden", timeout: 20_000 });
    verdicts.push({
      step: `${tag}: Withdraw changes the review title, Restore returns it, and Exit discards a second withdrawal`,
      pass: original !== title && authored === title && withdrawn === original && restored === title
        && withdrawnAgain === original && afterExit === title,
      evidence,
    });
    await withdraw.click({ timeout: 15_000 });
    await accept.waitFor({ state: "visible", timeout: 20_000 });
    const beforeDiscard = await waitTitle(original);
    await pane.page.locator('[id="ui.timeTravel.discard"]').click();
    const discarded = await waitTitle(title);
    const draftControlVisible = await accept.isVisible();
    Object.assign(evidence, { beforeDiscard, discarded, draftControlVisible });
    if (verifyDiscardBand) {
      const band = pane.page.locator("[data-semio-time-travel]");
      const bandClosed = await band.waitFor({ state: "hidden", timeout: 20_000 }).then(() => true, () => false);
      const stageAfter = bandClosed ? null : await band.getAttribute("data-semio-time-travel");
      verdicts.push({
        step: "history-discard-band: publishing Discard also updates the editing controls",
        pass: beforeDiscard === original && discarded === title && bandClosed,
        evidence: { beforeDiscard, discarded, bandClosed, stageAfter, notices: await pane.notices() },
      });
    }
    verdicts.push({
      step: tag + ": Discard drops the withdrawn draft and restores the title",
      pass: beforeDiscard === original && discarded === title,
      evidence: { authored, original, beforeDiscard, discarded, draftControlVisible },
    });
  } finally {
    await writeFile(join(out, `${tag}.json`), JSON.stringify({ ...evidence, notices: await pane.notices() }, null, 1));
    await pane.context.close();
  }
}

/** 🏷️ Checkpoint and alternative verbs on a new document: Commit Checkpoint, Checkout Checkpoint, Create Alternative, Switch Alternative, each verified by the visible text and the saved file. */
async function checkpoints(browser: Browser, language: "en" | "de") {
  const pane = await session(browser, loc(language), `ckpt-${language}`);
  const tag = `ckpt-${language}`;
  const log: Record<string, unknown>[] = [];
  const shown = async (word: string) => (await pane.text()).includes(word);
  try {
    await pane.insertText("AlphaText");
    const commit = await pane.press("commitCheckpoint");
    await pane.page.waitForTimeout(2000);
    log.push({ commit, notices: await pane.notices(), alerts: await pane.alerts() });
    await pane.insertText("BetaText");
    const betaShown = await shown("BetaText");
    const checkout = await pane.press("checkoutCheckpoint");
    await pane.page.waitForTimeout(3000);
    const afterCheckout = { alpha: await shown("AlphaText"), beta: await shown("BetaText"), notices: (await pane.notices()).slice(-3), alerts: await pane.alerts() };
    await pane.shot(`${tag}-1-checkout`);
    const savedCheckout = await saveOrEmpty(pane, `${tag}-checkout.pdf`);
    const oracleCheckout = savedCheckout.bytes.byteLength > 0 ? check(savedCheckout.path, "has=AlphaText", "lacks=BetaText") : undefined;
    verdicts.push({ step: `${tag}: Commit Checkpoint then Checkout Checkpoint returns the document to the committed state`, pass: betaShown && afterCheckout.alpha && !afterCheckout.beta && oracleCheckout?.ok === true, evidence: { commit, betaShown, checkout, afterCheckout, oracle: oracleCheckout?.output } });
    const alt = await pane.press("createAlternative");
    await pane.page.waitForTimeout(2500);
    await pane.insertText("GammaText");
    const gammaShown = await shown("GammaText");
    log.push({ alt, gammaShown });
    await history(pane);
    await pane.shot(`${tag}-2-alternatives`);
    log.push({ altRows: await pane.page.evaluate(() => [...document.querySelectorAll('[id*="framework.history.alternative"]')].map(element => `${element.tagName}|${element.id.slice(-70)}|${(element.textContent ?? "").replace(/\s+/gu, " ").slice(0, 80)}`)) });
    const choose = async (rowText: RegExp) => {
      const result = await rowButton(pane, /framework\.history\.alternative\./u, /^(Switch|Wechseln)/u, rowText);
      await pane.page.waitForTimeout(3500);
      return { result, notices: (await pane.notices()).slice(-2), alerts: await pane.alerts() };
    };
    const toMain = await choose(language === "en" ? /Main line/u : /Haupt/u);
    log.push({ toMain });
    const betaAfterMain = await shown("BetaText");
    const gammaAfterMain = await shown("GammaText");
    const alphaAfterMain = await shown("AlphaText");
    await pane.shot(`${tag}-3-main`);
    const savedMain = await saveOrEmpty(pane, `${tag}-main.pdf`);
    const oracleMain = savedMain.bytes.byteLength > 0 ? check(savedMain.path, "has=AlphaText", "has=BetaText", "lacks=GammaText") : undefined;
    verdicts.push({ step: `${tag}: Create Alternative then Switch Alternative to the main line drops the alternative's edit`, pass: gammaShown && !gammaAfterMain && alphaAfterMain && betaAfterMain && oracleMain?.ok === true, evidence: { toMain, gammaShown, gammaAfterMain, alphaAfterMain, betaAfterMain, oracle: oracleMain?.output } });
    const toAlt = await choose(/^(?!.*(Main line|Haupt)).*(Alternative|Alternat)/u);
    log.push({ toAlt });
    const gammaBack = await waitText(pane, "GammaText", true);
    const betaBack = await shown("BetaText");
    await pane.shot(`${tag}-4-alt`);
    const savedAlt = await saveOrEmpty(pane, `${tag}-alt.pdf`);
    const oracleAlt = savedAlt.bytes.byteLength > 0 ? check(savedAlt.path, "has=AlphaText", "lacks=BetaText", "has=GammaText") : undefined;
    verdicts.push({ step: `${tag}: Switch Alternative back restores the alternative's edit`, pass: gammaBack && !betaBack && oracleAlt?.ok === true, evidence: { toAlt, gammaBack, betaBack, oracle: oracleAlt?.output } });
    for (const [kind, file, beta, gamma] of [["checkpoint", savedCheckout, false, false], ["main", savedMain, true, false], ["alternative", savedAlt, false, true]] as const) {
      const opened = file.bytes.byteLength > 0 ? await pane.open(file.path) : undefined;
      const accepted = opened?.notice.startsWith("shell.documentTransfer.file-opened|") === true;
      const matches = (text: string) => text.includes("AlphaText") && text.includes("BetaText") === beta && text.includes("GammaText") === gamma;
      let body = await pane.text();
      for (const deadline = Date.now() + 15_000; accepted && !matches(body) && Date.now() < deadline; body = await pane.text()) {
        await pane.page.waitForTimeout(200);
      }
      verdicts.push({ step: `${tag}: reopened ${kind} contains its expected edits`, pass: accepted && matches(body),
        evidence: { notice: opened?.notice, alpha: body.includes("AlphaText"), beta: body.includes("BetaText"), gamma: body.includes("GammaText") } });
    }
    consoleVerdict(`${tag}`, pane);
  } finally { await writeFile(join(out, `${tag}.json`), JSON.stringify(log, null, 1)); await pane.context.close(); }
}

/** ✏️ History edit of the title mutation on a new document: Edit, change the title input, Accept, Finalize, then the finalize dialog choice (`new` alternative, `overwrite`, or `back`); verifies title in UI and saved file. */
async function titleHistoryEdit(browser: Browser, language: "en" | "de", choice: "new" | "overwrite" | "back") {
  const tag = `tedit-${choice}-${language}`;
  const pane = await session(browser, loc(language), tag);
  const log: Record<string, unknown>[] = [];
  const inv = async () => (await historyInventory(pane)).map(line => line.slice(-130)).filter(line => /editor|timeTravel|finali|dialog/u.test(line) && !/input\.content/u.test(line));
  try {
    const first = `Before ${tag}`;
    const second = `After ${tag}`;
    await pane.setTitle(language, first);
    await history(pane);
    let rowId: string | null = null;
    for (const deadline = Date.now() + 15_000; rowId === null && Date.now() < deadline; await pane.page.waitForTimeout(500)) rowId = await pane.page.evaluate(() => [...document.querySelectorAll('[id*="framework.history.entry."]')].find(element => /Set document info|Dokumentinfo/u.test(element.textContent ?? ""))?.id ?? null);
    await pane.page.locator(`[id="${rowId}"]`).first().locator("button").first().click({ force: true, timeout: 5000 });
    await pane.page.locator('[id*="framework.history.mutation."]').first().waitFor({ state: "attached", timeout: 10_000 });
    log.push({ edit: await rowButton(pane, /framework\.history\.mutation\./u, /^(Edit|Bearbeiten)/u) });
    await pane.page.waitForTimeout(3000);
    const inputs = await pane.page.evaluate(() => [...document.querySelectorAll('input[id*="framework.history.editor.input"]')].map(element => `${element.id.slice(-70)}|${element.getAttribute("aria-label")}|${(element as HTMLInputElement).value}`));
    log.push({ inputs, inv: await inv() });
    await pane.shot(`${tag}-1-editing`);
    const titleInput = pane.page.locator('input[id*="framework.history.editor.input"]').filter({ hasNot: pane.page.locator("none") }).first();
    const target = await pane.page.evaluate(word => [...document.querySelectorAll('input[id*="framework.history.editor.input"]')].find(element => (element as HTMLInputElement).value.includes(word))?.id ?? null, first);
    if (target === null) throw new Error(`no input holding the title: ${JSON.stringify(inputs)}`);
    const field = pane.page.locator(`[id="${target}"]`).first();
    await field.fill(second);
    await field.press("Tab");
    await pane.page.waitForTimeout(2500);
    const acceptDisabled = await pane.page.evaluate(() => (document.querySelector('[id$="framework.history.editor.accept"]') as HTMLButtonElement | null)?.disabled);
    log.push({ acceptDisabled, notices: (await pane.notices()).slice(-2) });
    await pane.shot(`${tag}-2-input`);
    const bar = async (name: RegExp) => { const button = pane.page.getByRole("button", { name }).last(); if (await button.count() === 0) return "absent"; await button.click({ force: true, timeout: 5000 }); await pane.page.waitForTimeout(2500); return "clicked"; };
    log.push({ accept: await bar(/^(Accept draft|Entwurf übernehmen)/u) });
    await pane.shot(`${tag}-3-accepted`);
    const buttons = () => pane.page.evaluate(() => [...document.querySelectorAll("button,[role=button],[role=menuitem]")].filter(element => (element as HTMLElement).offsetParent !== null && /edit|history|finali|accept|discard|alternative|overwrite|back|commit|abschl|verlauf|entwurf|überschreib|zurück/iu.test(`${element.id} ${element.textContent}`)).map(element => `${element.id.slice(-70)}|${(element.textContent ?? "").trim().slice(0, 40)}|${(element as HTMLButtonElement).disabled}`));
    log.push({ afterAccept: await buttons(), inv: await inv(), titleShown: await pane.titleValue(language) });
    log.push({ finalizeClick: await bar(/^(Finalize|Abschließen|Verlaufsbearbeitung abschließen)/u) });
    await pane.shot(`${tag}-4-finalize`);
    log.push({ afterFinalize: await buttons(), dialog: await pane.page.evaluate(() => [...document.querySelectorAll('[role=dialog],[role=alertdialog]')].map(element => (element.textContent ?? "").replace(/\s+/gu, " ").slice(0, 300))) });
    const dialogId = choice === "new" ? "ui.dialog.submit" : choice === "overwrite" ? "ui.dialog.choice.overwrite" : "ui.dialog.cancel";
    log.push({ choiceClick: await clickUncovered(pane.page, `[id="${dialogId}"]`) });
    await pane.page.waitForTimeout(5000);
    await pane.shot(`${tag}-5-after-choice`);
    log.push({ afterChoice: await buttons(), inv: await inv(), titleShown: await pane.titleValue(language), notices: (await pane.notices()).slice(-3), alerts: (await pane.alerts()).slice(0, 5) });
    if (choice === "back") { log.push({ exit: await clickUncovered(pane.page, '[id="ui.timeTravel.exit"]') }); await pane.page.waitForTimeout(3000); }
    const titleAfter = await pane.titleValue(language);
    let saved = await saveOrEmpty(pane, `${tag}.pdf`);
    const firstSaveBytes = saved.bytes.byteLength;
    const retries: unknown[] = [];
    if (firstSaveBytes === 0) {
      await pane.page.waitForTimeout(3000);
      saved = await saveOrEmpty(pane, `${tag}-retry.pdf`);
      retries.push({ retry: "plain second save", bytes: saved.bytes.byteLength });
      if (saved.bytes.byteLength === 0) {
        await pane.insertText("AfterFinalize");
        saved = await saveOrEmpty(pane, `${tag}-after-edit.pdf`);
        retries.push({ retry: "save after one more edit", bytes: saved.bytes.byteLength });
      }
    }
    const expected = choice === "back" ? first : second;
    const oracleResult = saved.bytes.byteLength > 0 ? check(saved.path, `title=${expected}`) : undefined;
    const reopened = oracleResult?.ok ? await pane.open(saved.path) : undefined;
    const reopenedTitle = reopened?.notice.startsWith("shell.documentTransfer.file-opened|") ? await pane.titleValue(language) : undefined;
    verdicts.push({ step: `${tag}: history edit of the title, Finalize, dialog choice ${choice}: UI title, saved file and reopened title`, pass: titleAfter === expected && oracleResult?.ok === true && reopenedTitle === expected, evidence: { choice, firstSaveBytes, retries, titleAfter, expected, oracle: oracleResult?.output, reopened, reopenedTitle, log: log.map(entry => JSON.stringify(entry).slice(0, 400)) } });
    consoleVerdict(tag, pane);
  } finally { await writeFile(join(out, `${tag}.json`), JSON.stringify(log, null, 1)); await pane.shot(`${tag}-final`).catch(() => undefined); await pane.context.close(); }
}

/** 🔬️ Probe: argument fields of the Details actions and the shell controls. */
async function probeMisc(browser: Browser) {
  const pane = await session(browser, "en-US", "probe-misc");
  const log: unknown[] = [];
  try {
    await pane.open(fixture);
    await pane.page.waitForTimeout(3000);
    for (const id of ["insertSnapshotValue", "removeSnapshotValue", "moveSnapshotValue", "renameSnapshotKey", "replaceSnapshotSource", "set-page-box"]) {
      await pane.press(id);
      await pane.page.waitForTimeout(1200);
      log.push({ id, args: (await args(pane)).filter(arg => /input$/u.test(arg)) });
    }
    log.push({ nav: await pane.page.evaluate(() => [...document.querySelectorAll("button")].map(button => `${button.id}|${(button.textContent ?? "").trim().slice(0, 30)}`).filter(line => /navbar|panel|task|command/iu.test(line)) ) });
    await writeFile(join(out, "probe-misc.json"), JSON.stringify(log, null, 1));
    verdicts.push({ step: "probe-misc", pass: true, evidence: {} });
  } finally { await pane.context.close(); }
}

const fillAndRun = async (pane: Awaited<ReturnType<typeof session>>, id: string, values: Record<string, string>) => {
  await pane.press(id);
  if (await (await pane.field(id, Object.keys(values)[0]!)).count() === 0) await pane.press(id);
  for (const [key, value] of Object.entries(values)) await (await pane.field(id, key)).fill(value);
  const cursor = (await pane.notices()).length;
  const submitted = await pane.submit(id);
  await pane.page.waitForTimeout(2500);
  return { id, values, submitted, notices: (await pane.notices()).slice(cursor), alerts: (await pane.alerts()).filter(line => !/^(Viewport|local only|Ansicht|nur lokal)$/u.test(line)).slice(0, 3) };
};

/** 🗂️ Details-tree subject insertion and removal, independently checked in saved PDFs. */
async function detailsSubject(pane: Awaited<ReturnType<typeof session>>, language: "en" | "de", tag: string) {
  const subject = `Details Subject ${language}`;
  const initial = check(fixture, "pages=2", "info-missing=Subject", "info=Title:Original Title");
  if (!initial.ok) throw new Error(`Fixture does not have the expected metadata: ${initial.output}`);
  await pane.page.getByRole("tab", { name: "Details", exact: true }).first().click();
  const details = pane.page.locator('[data-window-id="s.stdio.window.snapshot-details"]').first();
  const infoId = detailsControlId("/info", "text").replace(/-text$/u, "");
  const info = details.locator(`[role="treeitem"][id$="/${infoId}"]`).first();
  await info.waitFor({ state: "visible", timeout: 60_000 });
  if (await info.getAttribute("aria-expanded") === "false") await info.click();
  const addSection = details.locator(`[id$="/${infoId}-missing-properties"][role="button"]`).first();
  await addSection.waitFor({ state: "visible", timeout: 30_000 });
  if (await addSection.getAttribute("aria-expanded") === "false") await addSection.click();
  const addSubject = details.getByRole("treeitem", { name: /\[subject\]$/u }).first();
  await addSubject.waitFor({ state: "visible", timeout: 30_000 });
  await addSubject.click();
  const input = details.locator(detailsControlSelector("/info/subject", "text")).first();
  await input.waitFor({ state: "visible", timeout: 30_000 });
  const inserted = await input.inputValue();
  await input.fill(subject);
  await input.blur();
  await pane.page.waitForFunction(value => (document.getElementById("window:pdf.object/pdf-page-subject") as HTMLInputElement | null)?.value === value, subject, { timeout: 30_000 });
  const added = await saveOrEmpty(pane, `${tag}-subject.pdf`);
  const addedOracle = added.bytes.byteLength ? check(added.path, "pages=2", "info=Title:Original Title", `info=Subject:${subject}`) : undefined;
  verdicts.push({ step: `${tag}: Details adds and edits subject, saves and independently verifies it`, pass: inserted === "" && addedOracle?.ok === true, evidence: { initial: initial.output, inserted, bytes: added.bytes.byteLength, oracle: addedOracle?.output } });
  const removeId = detailsControlId("/info/subject", "text").replace(/-text$/u, "-remove");
  const remove = details.locator(`[data-ui-node-key="${removeId}"]`).first();
  await remove.click({ timeout: 30_000 });
  await input.waitFor({ state: "detached", timeout: 30_000 });
  await pane.page.waitForFunction(() => (document.getElementById("window:pdf.object/pdf-page-subject") as HTMLInputElement | null)?.value === "", undefined, { timeout: 30_000 });
  const removed = await saveOrEmpty(pane, `${tag}-subject-removed.pdf`);
  const removedOracle = removed.bytes.byteLength ? check(removed.path, "pages=2", "info=Title:Original Title", "info-missing=Subject") : undefined;
  const reopened = removed.bytes.byteLength ? await pane.open(removed.path) : undefined;
  await pane.page.waitForFunction(() => (document.getElementById("window:pdf.object/pdf-page-subject") as HTMLInputElement | null)?.value === "", undefined, { timeout: 30_000 });
  verdicts.push({ step: `${tag}: Details removes subject, saves and independently verifies it`, pass: removedOracle?.ok === true && reopened?.notice.startsWith("shell.documentTransfer.file-opened|") === true, evidence: { bytes: removed.bytes.byteLength, oracle: removedOracle?.output, reopened: reopened?.notice } });
}

/** 🔑️ Edits the typed key field of a retained PDF dictionary entry through the Details tree. */
async function detailsDictionaryKey(pane: Awaited<ReturnType<typeof session>>, language: "en" | "de", tag: string) {
  const navigation = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🧭️navigation/navigation.pdf";
  const before = check(navigation, "pages=4", "title=Prüfbericht", "info=Custom:/Value", "info-missing=RenamedCustom");
  if (!before.ok) throw new Error(`Dictionary fixture differs: ${before.output}`);
  const opened = await pane.open(navigation);
  if (!opened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error(opened.notice);
  await pane.page.getByRole("tab", { name: language === "en" ? "Source" : "Quelle", exact: true }).first().click();
  const source = pane.page.locator('[data-ui-node-key="stdio-snapshot-source-draft"] .semio-text-editor-host textarea').first();
  await source.waitFor({ state: "visible", timeout: 60_000 });
  const snapshot = JSON.parse(await source.inputValue()) as { info?: { extra?: { key: string }[] } };
  const index = snapshot.info?.extra?.findIndex(entry => entry.key === "Custom") ?? -1;
  if (index < 0) throw new Error("Source snapshot does not contain the fixture's Custom entry");
  await pane.page.getByRole("tab", { name: "Details", exact: true }).first().click();
  const details = pane.page.locator('[data-window-id="s.stdio.window.snapshot-details"]').first();
  for (const path of ["/info", "/info/extra", `/info/extra/${index}`]) {
    const id = detailsControlId(path, "text").replace(/-text$/u, "");
    const row = details.locator(`[role="treeitem"][id$="/${id}"]`).first();
    await row.waitFor({ state: "visible", timeout: 60_000 });
    if (await row.getAttribute("aria-expanded") === "false") await row.click();
  }
  const field = details.locator(detailsControlSelector(`/info/extra/${index}/key`, "text")).first();
  await field.waitFor({ state: "visible", timeout: 30_000 });
  const original = await field.inputValue();
  if (original !== "Custom") throw new Error(`Expected Custom entry, got ${original}`);
  await field.fill("RenamedCustom");
  await field.blur();
  await pane.page.waitForTimeout(1000);
  const saved = await saveOrEmpty(pane, `${tag}-dictionary-key.pdf`);
  const result = saved.bytes.byteLength ? check(saved.path, "pages=4", "title=Prüfbericht", "info=RenamedCustom:/Value", "info-missing=Custom") : undefined;
  const reopened = saved.bytes.byteLength ? await pane.open(saved.path) : undefined;
  verdicts.push({ step: `${tag}: Details edits an existing dictionary entry key and independently verifies the saved PDF`, pass: result?.ok === true && reopened?.notice.startsWith("shell.documentTransfer.file-opened|") === true, evidence: { index, original, bytes: saved.bytes.byteLength, oracle: result?.output, reopened: reopened?.notice } });
}

/** 🔑️ Exercises the keyed collection's dedicated RenameKey control and checks the saved document. */
async function detailsRenameKey(pane: Awaited<ReturnType<typeof session>>, language: "en" | "de", tag: string) {
  const navigation = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🧭️navigation/navigation.pdf";
  const before = check(navigation, "pages=4", "title=Prüfbericht", "info=Custom:/Value", "info-missing=RenamedCustom", "info-missing=FinalCustom");
  if (!before.ok) throw new Error(`Rename fixture differs: ${before.output}`);
  const opened = await pane.open(navigation);
  if (!opened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error(opened.notice);
  const sourceTab = pane.page.getByRole("tab", { name: language === "en" ? "Source" : "Quelle", exact: true }).first();
  const source = pane.page.locator('[data-ui-node-key="stdio-snapshot-source-draft"] .semio-text-editor-host textarea').first();
  await sourceTab.click();
  await source.waitFor({ state: "visible", timeout: 60_000 });
  const snapshot = JSON.parse(await source.inputValue()) as { info?: { extra?: { key: string }[] } };
  const initialKeys = snapshot.info?.extra?.map(entry => entry.key) ?? [];
  const index = initialKeys.indexOf("Custom");
  if (index < 0 || initialKeys.filter(key => key === "Custom").length !== 1) throw new Error("Source snapshot lacks a unique Custom entry");
  await pane.page.getByRole("tab", { name: "Details", exact: true }).first().click();
  const details = pane.page.locator('[data-window-id="s.stdio.window.snapshot-details"]').first();
  for (const path of ["/info", "/info/extra", `/info/extra/${index}`]) {
    const id = detailsControlId(path, "text").replace(/-text$/u, "");
    const row = details.locator(`[role="treeitem"][id$="/${id}"]`).first();
    await row.waitFor({ state: "visible", timeout: 60_000 });
    if (await row.getAttribute("aria-expanded") === "false") await row.click();
  }
  const keyId = detailsControlId(`/info/extra/${index}`, "text").replace(/-text$/u, "-key");
  const scalarId = detailsControlId(`/info/extra/${index}/key`, "text");
  const key = details.locator(`[data-ui-node-key="${keyId}"]`).first();
  await key.waitFor({ state: "visible", timeout: 30_000 });
  const original = await key.inputValue();
  if (original !== "Custom") throw new Error(`Expected RenameKey control for Custom, got ${original}`);
  for (const name of ["RenamedCustom", "FinalCustom"]) {
    await key.fill(name);
    await key.blur();
    await pane.page.waitForFunction(({ id, value }) => (document.querySelector(`[data-ui-node-key="${id}"]`) as HTMLInputElement | null)?.value === value, { id: scalarId, value: name }, { timeout: 30_000 });
  }
  const saved = await saveOrEmpty(pane, `${tag}-rename.pdf`);
  const result = saved.bytes.byteLength ? check(saved.path, "pages=4", "title=Prüfbericht", "info=FinalCustom:/Value", "info-missing=Custom", "info-missing=RenamedCustom") : undefined;
  const reopened = saved.bytes.byteLength ? await pane.open(saved.path) : undefined;
  await sourceTab.click();
  await source.waitFor({ state: "visible", timeout: 60_000 });
  const after = JSON.parse(await source.inputValue()) as { info?: { extra?: { key: string }[] } };
  const afterKeys = after.info?.extra?.map(entry => entry.key) ?? [];
  const expectedKeys = initialKeys.map((name, at) => at === index ? "FinalCustom" : name);
  verdicts.push({ step: `${tag}: Details renames a dictionary key and independently verifies the saved PDF`, pass: result?.ok === true && reopened?.notice.startsWith("shell.documentTransfer.file-opened|") === true && JSON.stringify(afterKeys) === JSON.stringify(expectedKeys), evidence: { index, keyId, original, initialKeys, afterKeys, bytes: saved.bytes.byteLength, oracle: result?.output, reopened: reopened?.notice, binding: "RenameKey control; dispatch contract covered by mounted renderer test" } });
}

/** 🗂️ Details-window actions and the page box on the fixture, saved and read back by the oracle. */
async function detailsAndBoxes(browser: Browser, language: "en" | "de") {
  const tag = `det-${language}`;
  const pane = await session(browser, loc(language), tag);
  const steps: unknown[] = [];
  try {
    await pane.open(fixture);
    await pane.page.waitForTimeout(3000);
    await detailsSubject(pane, language, tag);
    steps.push(await pane.act("set-page-box", { page: "1", text: "crop", x: "10", y: "20", width: "500", height: "700" }));
    const cropBox = "10 20 510 720";
    const crop = pane.page.locator('[id$="/pdf-page-crop-box"]').first();
    const applied = await pane.page.waitForFunction(value => (document.getElementById("window:pdf.object/pdf-page-crop-box") as HTMLInputElement | null)?.value === value, cropBox, { timeout: 20_000 }).then(() => true, () => false);
    await pane.shot(`${tag}-1-edited`);
    const saved = await saveOrEmpty(pane, `${tag}.pdf`);
    const result = saved.bytes.byteLength > 0 ? check(saved.path, "pages=2", "crop=0:10,20,510,720", "info=Title:Original Title") : undefined;
    verdicts.push({ step: `${tag}: Set Page Box, Save, third-party reader`, pass: applied && result?.ok === true, evidence: { applied, steps, oracle: result?.output } });
    const again = saved.bytes.byteLength > 0 ? await pane.open(saved.path) : undefined;
    await pane.page.waitForTimeout(2000);
    await pane.shot(`${tag}-2-reopened`);
    const reopenedCrop = await crop.inputValue();
    verdicts.push({ step: `${tag}: reopen shows the box change`, pass: again?.notice.startsWith("shell.documentTransfer.file-opened|") === true && reopenedCrop === cropBox, evidence: { notice: again?.notice, reopenedCrop } });
    await detailsDictionaryKey(pane, language, tag);
    await detailsRenameKey(pane, language, tag);
    consoleVerdict(tag, pane);
  } finally { await pane.context.close(); }
}

/** 🎯️ Runs the RenameKey witness independently of the broader Details sweep. */
async function renameKeyJourney(browser: Browser, language: "en" | "de") {
  const tag = `det-${language}`;
  const pane = await session(browser, loc(language), `rename-${language}`);
  try { await detailsRenameKey(pane, language, tag); consoleVerdict(tag, pane); }
  finally { await pane.context.close(); }
}

/** 🐚️ Shell: Editor/Viewer toggle keeps the document, the Command palette lists actions, the Tasks panel opens. */
async function shellFeatures(browser: Browser) {
  const pane = await session(browser, "en-US", "shell");
  const log: Record<string, unknown> = {};
  try {
    const marker = "ShellKeep";
    await pane.setTitle("en", "Shell Title");
    await pane.insertText(marker);
    const clickId = (id: string) => clickUncovered(pane.page, `[id="${id}"]`);
    const activeRole = async (role: "editor" | "viewer") => {
      await pane.page.locator(`[id="playground.navbar.roles.${role}"][aria-pressed="true"]`).first().waitFor({ timeout: 45_000 });
      await pane.page.waitForFunction(text => document.body.innerText.includes(text) || [...document.querySelectorAll("textarea")].some(input => input.value.includes(text)), marker, { timeout: 45_000 });
      return role;
    };
    log.viewer = await clickId("playground.navbar.roles.viewer");
    log.viewerKeeps = await activeRole("viewer");
    await pane.shot("shell-1-viewer");
    log.editor = await clickId("playground.navbar.roles.editor");
    log.editorKeeps = await activeRole("editor");
    await pane.shot("shell-2-editor");
    const mod = process.platform === "darwin" ? "Meta" : "Control";
    await pane.page.keyboard.press(`${mod}+Alt+v`);
    log.keyViewer = await activeRole("viewer");
    await pane.page.keyboard.press(`${mod}+Alt+e`);
    log.keyEditor = await activeRole("editor");
    log.command = await clickId("framework.category.command");
    await pane.page.waitForTimeout(2500);
    await pane.shot("shell-3-command");
    const layoutCommand = pane.page.getByText(/^Insert PNG Image/u).first();
    if (!await layoutCommand.waitFor({ state: "visible", timeout: 5_000 }).then(() => true, () => false)) {
      await clickId("framework.category.command");
      await pane.page.waitForTimeout(2500);
      await pane.shot("shell-3b-command-retoggled");
    }
    await layoutCommand.waitFor({ state: "visible" });
    log.layoutCommand = await layoutCommand.innerText();
    log.tasks = await clickId("os.task-manager");
    const taskRow = pane.page.getByText("Maintenance", { exact: true }).first();
    await taskRow.waitFor({ state: "visible" });
    log.taskRow = await taskRow.evaluate(element => element.closest("tr")?.innerText ?? element.parentElement?.innerText);
    await pane.shot("shell-4-tasks");
    verdicts.push({ step: "shell: Editor/Viewer toggle keeps the document; Command and Tasks surfaces open", pass: log.viewerKeeps === "viewer" && log.editorKeeps === "editor" && log.keyViewer === "viewer" && log.keyEditor === "editor" && log.command === "ok" && /^Insert PNG Image/u.test(String(log.layoutCommand)) && log.tasks === "ok" && String(log.taskRow).includes("stdio-pdf"), evidence: log });
    consoleVerdict("shell", pane);
  } finally { await pane.context.close(); }
}

/** ⛔️ Opens the large thesis PDF, then looks in the Tasks panel and the shell for a cancel control while the open runs; presses it when present. */
async function cancelOpen(browser: Browser, language: "en" | "de" = "en") {
  const pane = await session(browser, loc(language), `cancel-${language}`);
  const marker = "Document before cancellation";
  try {
    const thesis = join(process.cwd(), "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🖼️assets/🎓️bachelor-thesis/🎓️bachelor-thesis.pdf");
    await pane.setTitle(language, marker);
    const tasks = await clickUncovered(pane.page, '[id="os.task-manager"]');
    const [chooser] = await Promise.all([pane.page.waitForEvent("filechooser", { timeout: 30_000 }), pane.press("openArtifactFile")]);
    const cursor = (await pane.notices()).length;
    await chooser.setFiles(thesis);
    const cancel = pane.page.locator("[data-semio-task-manager-cancel]").filter({ visible: true }).and(pane.page.getByRole("button", { name: /bachelor-thesis|document.transfer|open.artifact|open.file/iu })).first();
    const active = await cancel.waitFor({ state: "visible", timeout: 15_000 }).then(() => true, () => false);
    const taskId = active ? await cancel.getAttribute("data-semio-task-manager-cancel") : null;
    if (active) await cancel.click();
    const notice = active ? await pane.noticeWithCode("shell.documentTransfer.open-cancelled", language === "en" ? /cancel/iu : /abgebrochen/iu) : null;
    const hidden = taskId !== null && await pane.page.locator(`[data-semio-task-manager-cancel=${JSON.stringify(taskId)}]`).waitFor({ state: "hidden", timeout: 15_000 }).then(() => true, () => false);
    const title = await pane.titleValue(language);
    const notices = (await pane.notices()).slice(cursor);
    await pane.shot(`cancel-${language}-terminal`);
    verdicts.push({ step: language === "en" ? "shell: cancellation of a long Open" : "de shell: cancellation of a long Open", pass: active && notice !== null && hidden && title === marker && !notices.some(line => line.startsWith("shell.documentTransfer.file-opened|")), evidence: { tasks, active, taskId, notice, hidden, title, notices } });
  } finally { await pane.context.close(); }
}

/** 📄️ Object-window inline page buttons: Insert page after, Move page later, Remove page, saved and read by the oracle. */
async function objectButtons(browser: Browser, language: "en" | "de") {
  const tag = `obj-${language}`;
  const pane = await session(browser, loc(language), tag);
  const log: Record<string, unknown> = {};
  const pages = async () => (await pane.pageRows()).filter(row => /\/ \d+$/u.test(row)).map(row => row.split("/")[1]!.trim()).at(-1) ?? "?";
  const inline = async (key: string) => { const found = await clickUncovered(pane.page, `[id$="window:pdf.object/${key}"] button, [id$="window:pdf.object/${key}"]`); await pane.page.waitForTimeout(3000); return found; };
  try {
    await pane.open(fixture);
    await pane.page.waitForTimeout(3000);
    const title = language === "en" ? "Object Title" : "Objekttitel";
    await pane.setTitle(language, title);
    const languageField = pane.page.locator('input[id$="pdf-page-language"], [id$="window:pdf.object/pdf-page-language"] input').first();
    const languageFieldCount = await languageField.count();
    log.languageField = languageFieldCount;
    if (languageFieldCount > 0) { await languageField.fill("de-CH"); await languageField.press("Enter"); await pane.page.waitForTimeout(2000); }
    log.start = await pages();
    log.insert = await inline("pdf-insert-page");
    log.afterInsert = await pages();
    log.later = await inline("pdf-move-page-later");
    log.remove = await inline("pdf-remove-page");
    log.afterRemove = await pages();
    log.notices = (await pane.notices()).slice(-3);
    await pane.shot(`${tag}-1-edited`);
    const saved = await saveOrEmpty(pane, `${tag}.pdf`);
    const result = saved.bytes.byteLength > 0 ? check(saved.path, `pages=${log.afterRemove}`, `title=${title}`, "lang=de-CH") : undefined;
    verdicts.push({ step: `${tag}: Object window Insert page after, Move page later, Remove page, Language and the Title persist through Save`, pass: log.start === "2" && log.afterInsert === "3" && log.afterRemove === "2" && result?.ok === true, evidence: { log, oracle: result?.output.slice(0, 500) } });
    consoleVerdict(tag, pane);
  } finally { await pane.context.close(); }
}

/** ⌨️ Search palette (ui.search.toggle): lists the PDF window actions; picks Insert Page, fills the staged form, runs it and verifies two to three pages and the saved file. */
async function palette(browser: Browser, language: "en" | "de") {
  const tag = `pal-${language}`;
  const pane = await session(browser, loc(language), tag);
  const log: Record<string, unknown> = {};
  try {
    await pane.open(fixture);
    await pane.page.waitForTimeout(3000);
    const mod = process.platform === "darwin" ? "Meta" : "Control";
    await pane.page.keyboard.press(`${mod}+p`);
    await pane.page.waitForTimeout(1500);
    const input = pane.page.locator('[role="dialog"] input, [cmdk-input], input[placeholder*="earch"], input[placeholder*="uch"]').first();
    log.inputs = await pane.page.evaluate(() => [...document.querySelectorAll("input")].filter(element => (element as HTMLElement).offsetParent !== null && !/window:/u.test(element.id)).map(element => `${element.id}|${element.placeholder}|${element.getAttribute("role")}`));
    await pane.shot(`${tag}-1-open`);
    await input.fill(language === "en" ? "Insert Page" : "Seite einfügen");
    await pane.page.waitForTimeout(1200);
    const items = () => pane.page.evaluate(() => [...document.querySelectorAll('[role="option"],[cmdk-item]')].map(element => (element.textContent ?? "").trim().slice(0, 50)).slice(0, 12));
    log.items = await items();
    await pane.shot(`${tag}-2-filtered`);
    await pane.page.keyboard.press("Enter");
    await pane.page.waitForTimeout(2000);
    log.form = (await args(pane)).filter(arg => /insert-?page.*\.arg\./iu.test(arg));
    const values: Record<string, string> = { page: "2", width: "595", height: "842" };
    for (const [key, value] of Object.entries(values)) await (await pane.field("insert-page", key)).fill(value);
    log.submitted = await pane.submit("insert-page");
    await pane.page.waitForTimeout(3500);
    const rows = await pane.pageRows();
    log.rows = rows;
    await pane.shot(`${tag}-3-ran`);
    const saved = await saveOrEmpty(pane, `${tag}.pdf`);
    const result = saved.bytes.byteLength > 0 ? check(saved.path, "pages=3") : undefined;
    verdicts.push({ step: `${tag}: the search palette lists Insert Page and running it adds a page that Save keeps`, pass: (log.items as string[]).some(item => /Insert Page|Seite einfügen/u.test(item)) && rows.some(row => /\/ 3$/u.test(row)) && result?.ok === true, evidence: { log, oracle: result?.output.slice(0, 300) } });
    consoleVerdict(tag, pane);
  } finally { await writeFile(join(out, `${tag}.json`), JSON.stringify(log, null, 1)); await pane.context.close(); }
}

/** ↩️ Revert to Command: hover the Insert Text entry, open its row menu, read the items, choose Backwards and verify the document state. */
async function revertToCommand(browser: Browser, language: "en" | "de") {
  const tag = `rev-${language}`;
  const pane = await session(browser, loc(language), tag);
  const log: Record<string, unknown> = {};
  try {
    await pane.insertText("RevertFirst");
    await pane.insertText("RevertSecond");
    await history(pane);
    const rowIds = await pane.page.evaluate(() => [...document.querySelectorAll('[id*="framework.history.entry."]')].filter(element => /Insert Text|Text einfügen/u.test(element.textContent ?? "") && !/mutation/u.test(element.id)).map(element => element.id));
    log.rowIds = rowIds;
    const older = pane.page.locator(`[id="${rowIds.at(-1)}"]`).first();
    await older.click({ button: "right", timeout: 4000 });
    await pane.page.waitForTimeout(800);
    const items = await pane.page.evaluate(() => [...document.querySelectorAll('[role="menuitem"]')].map(element => (element.textContent ?? "").trim()));
    log.menu = items;
    await pane.shot(`${tag}-1-menu`);
    const item = pane.page.getByRole("menuitem", { name: language === "en" ? /Backwards/u : /Rückwärts|Zurück/u }).first();
    log.itemFound = await item.count();
    if (log.itemFound === 1) await item.click({ force: true, timeout: 4000 });
    await pane.page.waitForTimeout(3500);
    log.notices = await pane.notices();
    const secondGone = await waitText(pane, "RevertSecond", false);
    const firstKept = (await pane.text()).includes("RevertFirst");
    await pane.shot(`${tag}-2-reverted`);
    const saved = await saveOrEmpty(pane, `${tag}.pdf`);
    const result = saved.bytes.byteLength > 0 ? check(saved.path, "has=RevertFirst", "lacks=RevertSecond") : undefined;
    const reopened = result?.ok ? await pane.open(saved.path) : undefined;
    const reopenedText = reopened?.notice.startsWith("shell.documentTransfer.file-opened|") ? await pane.text() : "";
    const reopenedMatches = reopenedText.includes("RevertFirst") && !reopenedText.includes("RevertSecond");
    verdicts.push({ step: `${tag}: Revert to Command rewinds to the selected entry and persists through Save and Open`, pass: log.itemFound === 1 && secondGone && firstKept && result?.ok === true && reopenedMatches, evidence: { log, secondGone, firstKept, oracle: result?.output.slice(0, 300), reopened, reopenedMatches } });
    consoleVerdict(tag, pane);
  } finally { await writeFile(join(out, `${tag}.json`), JSON.stringify(log, null, 1)); await pane.context.close(); }
}

/** 🔬️ Probe: where the viewer's WebGPU adapter request comes from and how its refusal is handled. */
async function webgpuProbe(browser: Browser) {
  const pane = await session(browser, "en-US", "webgpu");
  const log: Record<string, unknown> = {};
  try {
    await pane.page.addInitScript(() => {
      const seen: string[] = [];
      Object.defineProperty(window, "__gpuProbe", { value: seen });
      const gpu = (navigator as unknown as { gpu?: { requestAdapter: (...args: unknown[]) => Promise<unknown> } }).gpu;
      if (gpu) gpu.requestAdapter = async () => { seen.push("requestAdapter -> null"); return null; };
      window.addEventListener("unhandledrejection", event => seen.push(`unhandledrejection: ${String(event.reason)}`));
    });
    await pane.page.reload();
    await pane.page.waitForTimeout(6000);
    log.hasGpu = await pane.page.evaluate(() => "gpu" in navigator);
    const marker = "GPU fallback PDF";
    await pane.insertText(marker);
    await pane.page.locator('[id="playground.navbar.roles.viewer"]').first().click({ force: true });
    await pane.page.waitForTimeout(12_000);
    log.probe = await pane.page.evaluate(() => [...((window as unknown as { __gpuProbe?: string[] }).__gpuProbe ?? [])]);
    log.canvases = await pane.page.evaluate(() => [...document.querySelectorAll("canvas")].map(canvas => `${canvas.width}x${canvas.height}|${canvas.id}|${canvas.className.slice(0, 40)}|${canvas.closest("[data-slot]")?.getAttribute("data-slot")}|${canvas.parentElement?.id ?? ""}|ctx2d=${!!canvas.getContext("2d")}`));
    log.faults = pane.faults;
    const rejections = (log.probe as string[]).filter(entry => entry.startsWith("unhandledrejection:"));
    const adapterFaults = pane.faults.filter(entry => /no WebGPU adapter/i.test(entry));
    const fallback = await pane.page.locator(".semio-text-editor-host textarea").evaluateAll((nodes, text) => nodes.some(node => (node as HTMLTextAreaElement).value.includes(text)), marker);
    log.fallbackShowsDocument = fallback;
    verdicts.push({ step: "viewer presents the document without an unhandled GPU failure", pass: fallback && rejections.length === 0 && adapterFaults.length === 0, evidence: log });
  } finally { await writeFile(join(out, "webgpu.json"), JSON.stringify(log, null, 1)); await pane.context.close(); }
}

/** 🔬️ Probe: the Details Source section and the inline buttons. */
async function probeDetailsInline(browser: Browser) {
  const pane = await session(browser, "en-US", "probe-det-inline");
  const log: Record<string, unknown> = {};
  try {
    await pane.open(fixture);
    await pane.page.waitForTimeout(3000);
    const toggle = pane.page.locator('[id$="stdio-snapshot-details-source"]').first();
    log.sourceToggle = await toggle.count();
    await toggle.click({ force: true, timeout: 4000 }).catch(() => undefined);
    await pane.page.waitForTimeout(1500);
    log.source = await pane.page.evaluate(() => [...document.querySelectorAll('[id*="snapshot-details-source"] textarea, [id*="snapshot-details-source"] input, [id*="snapshot-details-source"] pre, [id*="snapshot-details-source"] code')].map(element => `${element.tagName}|${element.id.slice(-60)}|${((element as HTMLInputElement).value ?? element.textContent ?? "").slice(0, 300)}`));
    const rootAdd = pane.page.locator('[id$="stdio-snapshot-details-root-add-untyped"]');
    log.addBefore = await rootAdd.evaluate(element => element.outerHTML.slice(0, 6000));
    await rootAdd.click({ force: true, timeout: 5000 });
    await pane.page.waitForTimeout(2000);
    log.addAfter = await rootAdd.evaluate(element => element.parentElement?.outerHTML.slice(0, 12000));
    log.rows = await pane.page.evaluate(() => [...document.querySelectorAll('[id*="snapshot-details"] [id], [id$="-add-0"], [id$="-up"]')].map(element => `${element.tagName}|${element.id.slice(-100)}|${element.getAttribute("aria-label") ?? (element.textContent ?? "").replace(/\s+/gu, " ").trim().slice(0, 50)}`).slice(0, 100));
    await pane.shot("probe-det-inline");
    verdicts.push({ step: "probe-det-inline", pass: true, evidence: log });
  } finally { await writeFile(join(out, "probe-det-inline.json"), JSON.stringify(log, null, 1)); await pane.context.close(); }
}

/** 🧩️ Replaces the PDF source and exercises the Details tree against a distinguishable page. */
async function detailsInline(browser: Browser, language: "en" | "de") {
  const tag = `deti-${language}`;
  const pane = await session(browser, loc(language), tag);
  const log: Record<string, unknown> = {};
  const root = pane.page.locator('[id="framework.window.sStdioWindowSnapshotDetails"]');
  const source = pane.page.locator('[data-ui-node-key="stdio-snapshot-source-draft"] .semio-text-editor-host textarea').first();
  const expectedCrop = "10 20 510 720";
  const expectedBox = [10, 20, 510, 720];
  const title = `Replaced ${tag}`;
  const revealSource = async () => {
    await pane.page.getByRole("tab", { name: language === "en" ? "Source" : "Quelle", exact: true }).first().click();
    await source.waitFor({ state: "visible", timeout: 30_000 });
  };
  const revealDetails = async () => pane.page.getByRole("tab", { name: "Details", exact: true }).first().click();
  const readSource = async () => {
    await revealSource();
    return JSON.parse(await source.inputValue({ timeout: 5000 })) as { info?: Record<string, unknown>; pages: { cropBox?: number[] }[] };
  };
  try {
    await pane.open(fixture);
    await pane.act("set-page-box", { page: "1", text: "crop", x: "10", y: "20", width: "500", height: "700" });
    await pane.page.waitForFunction(value => (document.getElementById("window:pdf.object/pdf-page-crop-box") as HTMLInputElement | null)?.value === value, expectedCrop, { timeout: 20_000 });
    await revealSource();
    const before = await readSource();
    const replacement = JSON.stringify({ ...before, info: { ...before.info, title } }, null, 2);
    const inputId = await source.getAttribute("id");
    if (inputId?.endsWith(".textbox")) {
      await source.focus();
      await source.press("ControlOrMeta+A");
      await source.evaluate((node, value) => {
        const clipboard = new DataTransfer();
        clipboard.setData("text/plain", value);
        node.dispatchEvent(new ClipboardEvent("paste", { clipboardData: clipboard, bubbles: true, cancelable: true }));
      }, replacement);
    } else if (inputId?.endsWith(".editor")) {
      await source.fill(replacement);
      await source.blur();
    } else throw new Error(`Unknown Source textarea: ${inputId}`);
    await pane.page.waitForFunction(({ id, value }) => {
      const field = document.getElementById(id) as HTMLTextAreaElement | null;
      return field?.value === value && field.closest('[data-dirty="true"]') !== null;
    }, { id: inputId, value: replacement }, { timeout: 30_000 });
    await pane.page.getByRole("button", { name: language === "en" ? "Apply" : "Anwenden", exact: true }).first().click();
    await revealDetails();
    await pane.page.waitForFunction(value => [...document.querySelectorAll("input,textarea")].some(element => (element as HTMLInputElement).value === value), title, { timeout: 60_000 });
    const applied = await pane.page.getByRole("textbox", { name: labels[language].title, exact: true }).first().evaluate(element => (element as HTMLInputElement).value);
    const saved = await saveOrEmpty(pane, `${tag}.pdf`);
    const result = saved.bytes.byteLength > 0 ? check(saved.path, `title=${title}`, "crop=0:10,20,510,720") : undefined;
    const reopened = saved.bytes.byteLength > 0 ? await pane.open(saved.path) : undefined;
    const titleAgain = await pane.titleValue(language);
    verdicts.push({ step: `${tag}: Source Apply then Save, third-party reader and reopen`, pass: result?.ok === true && titleAgain === title, evidence: { applied, titleAgain, notice: reopened?.notice, oracle: result?.output.slice(0, 500) } });

    await revealSource();
    const initialBoxes = (await readSource()).pages.map(page => page.cropBox ?? null);
    await revealDetails();
    const up = root.getByRole("button", { name: language === "en" ? "Move up" : "Nach oben", exact: true }).first();
    await up.click({ timeout: 5000 });
    await revealSource();
    await pane.page.waitForFunction(({ id, box }) => {
      const field = document.getElementById(id) as HTMLTextAreaElement | null;
      if (!field) return false;
      try {
        const pages = JSON.parse(field.value).pages as { cropBox?: number[] }[];
        return pages[0]?.cropBox == null && JSON.stringify(pages[1]?.cropBox) === JSON.stringify(box);
      } catch {
        return false;
      }
    }, { id: await source.getAttribute("id") ?? "", box: expectedBox }, { timeout: 20_000 }).catch(() => undefined);
    const movedBoxes = (await readSource()).pages.map(page => page.cropBox ?? null);
    const reordered = JSON.stringify(initialBoxes) === JSON.stringify([expectedBox, null]) && JSON.stringify(movedBoxes) === JSON.stringify([null, expectedBox]);
    verdicts.push({ step: `${tag}: inline Move up changes the order of the marked and unmarked pages`, pass: reordered, evidence: { initialBoxes, movedBoxes } });

    await revealDetails();
    const addMenu = root.locator('[id$="stdio-snapshot-details-root-add-untyped"][role="button"]');
    if (await addMenu.getAttribute("aria-expanded", { timeout: 5000 }) === "false") await addMenu.press("Enter");
    await pane.page.waitForFunction(() => document.querySelector('[id$="stdio-snapshot-details-root-add-untyped"][role="button"]')?.getAttribute("aria-expanded") === "true", undefined, { timeout: 20_000 });
    const section = root.locator('[data-tree-window-key="stdio-snapshot-details-root-add-untyped"]');
    await section.evaluate(element => element.scrollIntoView({ block: "start", inline: "nearest" }));
    const additions = [];
    const ranges: unknown[] = [];
    log.addRanges = ranges;
    for (let index = 0; index < 7; index++) {
      const before = Object.keys(await readSource());
      await revealDetails();
      const button = root.locator(`[id$="stdio-snapshot-details-root-add-${index}"]`).first();
      let found = false;
      let lastRange: unknown;
      for (const deadline = Date.now() + 20_000; Date.now() < deadline;) {
        const range = await section.evaluate(element => ({ offset: Number(element.getAttribute("data-tree-window-offset")), length: Number(element.getAttribute("data-tree-window-length")), total: Number(element.getAttribute("data-tree-window-total")) }));
        lastRange = range;
        if (range.offset <= index && index < range.offset + range.length && await button.isVisible()) { ranges.push({ index, ...range }); found = true; break; }
        if (index >= range.offset + range.length && range.length > 0) await section.evaluate(element => {
          let parent = element.parentElement;
          while (parent && !(parent.scrollHeight > parent.clientHeight && /auto|scroll/u.test(getComputedStyle(parent).overflowY))) parent = parent.parentElement;
          if (parent) parent.scrollBy({ top: Math.max(1, parent.clientHeight / 3), behavior: "instant" });
        });
        await pane.page.waitForTimeout(250);
      }
      if (!found) {
        log.addGeometry = await section.evaluate(element => {
          const box = (node: Element) => { const r = node.getBoundingClientRect(); return { top: r.top, bottom: r.bottom, height: r.height }; };
          const ancestors = [];
          for (let parent = element.parentElement; parent && ancestors.length < 24; parent = parent.parentElement) {
            const style = getComputedStyle(parent);
            ancestors.push({ id: parent.id, slot: parent.dataset.slot, overflow: style.overflowY, top: parent.scrollTop, client: parent.clientHeight, scroll: parent.scrollHeight, box: box(parent) });
          }
          const panel = element.closest('[id="framework.window.sStdioWindowSnapshotDetails"]') ?? document;
          const windows = [...panel.querySelectorAll("[data-tree-window-key]")].slice(0, 100).map(node => ({ key: node.getAttribute("data-tree-window-key"), path: node.getAttribute("data-tree-window-path"), total: node.getAttribute("data-tree-window-total"), offset: node.getAttribute("data-tree-window-offset"), length: node.getAttribute("data-tree-window-length"), box: box(node) }));
          return { box: box(element), path: element.getAttribute("data-tree-window-path"), viewport: { height: innerHeight, scrollY }, ancestors, windows };
        });
        await pane.shot(`${tag}-add-range-failure`).catch(() => undefined);
        ranges.push({ index, failed: true, range: lastRange });
        throw new Error(`Details Add row ${index} did not enter the visible published range`);
      }
      await button.waitFor({ state: "visible", timeout: 5000 });
      const label = await button.getAttribute("aria-label", { timeout: 5000 }) ?? await button.textContent();
      const cursor = (await pane.notices()).length;
      await button.click({ timeout: 5000 });
      await pane.page.waitForFunction(count => ((window as unknown as { __journeyNotices?: string[] }).__journeyNotices?.length ?? 0) > count, cursor, { timeout: 8000 }).catch(() => undefined);
      const newKeys = Object.keys(await readSource()).filter(key => !before.includes(key));
      additions.push({ label, newKeys, notices: (await pane.notices()).slice(cursor) });
    }
    log.additions = additions;
    const refusedAdds = additions.every(entry => entry.newKeys.length === 0 && entry.notices.length > 0);
    const localized = !/The operation was refused \(|Der Vorgang wurde abgelehnt \(/u.test(JSON.stringify(additions));
    verdicts.push({ step: `${tag}: every inline Add is refused where the schema forbids new keys, with a localized notice`, pass: refusedAdds && localized, evidence: { additions } });
    consoleExcept(tag, pane, /^warning: input #\d+ (?:insertSnapshotValue|setSnapshotValue|removeSnapshotValue|moveSnapshotValue|hostEvent) refused: dispatch-failed \(user[^)]*\) — (?:stdio\.snapshot-edit\.[a-z-]+|no kind edits '[^']*')$/u);
  } finally { await writeFile(join(out, `${tag}.json`), JSON.stringify(log, null, 1)); await pane.context.close(); }
}

await runSteps(["undo-rail-en", "undo-rail-de", "undo-keys-en", "fail-en"], { ...Object.fromEntries(["en", "de"].map(code => [`view-${code}`, (browser: Browser) => viewControls(browser, code as "en" | "de")])), ...Object.fromEntries(["en", "de"].map(code => [`obj-${code}`, (browser: Browser) => objectButtons(browser, code as "en" | "de")])), cancel: cancelOpen, "cancel-de": browser => cancelOpen(browser, "de"), ...Object.fromEntries(["en", "de"].map(code => [`deti-${code}`, (browser: Browser) => detailsInline(browser, code as "en" | "de")])), probeDetailsInline, webgpu: webgpuProbe, ...Object.fromEntries(["en", "de"].map(code => [`rev-${code}`, (browser: Browser) => revertToCommand(browser, code as "en" | "de")])), ...Object.fromEntries(["en", "de"].map(code => [`pal-${code}`, (browser: Browser) => palette(browser, code as "en" | "de")])), shell: shellFeatures, ...Object.fromEntries(["en", "de"].map(code => [`det-${code}`, (browser: Browser) => detailsAndBoxes(browser, code as "en" | "de")])), probeMisc, ...Object.fromEntries(["en", "de"].flatMap(code => ["new", "overwrite", "back"].map(choice => [`tedit-${choice}-${code}`, (browser: Browser) => titleHistoryEdit(browser, code as "en" | "de", choice as "new")]))), ...Object.fromEntries(["en", "de"].flatMap(code => [["history-filter-" + code, (browser: Browser) => historyFilter(browser, code as "en" | "de")], ["history-withdraw-" + code, (browser: Browser) => historyWithdrawRestore(browser, code as "en" | "de")], ["history-replay-" + code, (browser: Browser) => historyCancelRerun(browser, code as "en" | "de")]])), ckpt: (browser: Browser) => checkpoints(browser, "en"), "ckpt-de": (browser: Browser) => checkpoints(browser, "de"), probeSingle, "history-opened": (browser: Browser) => probeSingle(browser, true), "history-discard-band": browser => historyWithdrawRestore(browser, "en", true), probeView, probeHistory, probeHistory2, probeHistory3, probeHistory4, "hedit-en": browser => historyEdit(browser, "en"), "hedit-de": browser => historyEdit(browser, "de"),
  ...Object.fromEntries(["en", "de"].flatMap(code => [[`undo-rail-${code}`, (browser: Browser) => undoRedo(browser, code as "en" | "de", "rail")], [`undo-keys-${code}`, (browser: Browser) => undoRedo(browser, code as "en" | "de", "keys")], [`fail-${code}`, (browser: Browser) => failures(browser, code as "en" | "de")], [`rename-${code}`, (browser: Browser) => renameKeyJourney(browser, code as "en" | "de")]])) });

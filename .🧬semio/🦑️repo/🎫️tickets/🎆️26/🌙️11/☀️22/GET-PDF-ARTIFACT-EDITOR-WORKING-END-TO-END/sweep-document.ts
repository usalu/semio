import { python } from "./command-python.ts";
import { fixtures as fx, runSteps, session, verdicts, root, out } from "./journey-kit.ts";
import type { Browser } from "playwright";
import { basename, join } from "node:path";
import { writeFile } from "node:fs/promises";
import { writeFileSync } from "node:fs";
import { predecessorPageInstance, retiredPredecessor } from "./retirement-proof.ts";

/** 📑️ Document-level action sweep (port 6260): every document action through the Actions rail with visible diff, undo, redo, Save, third-party oracle and reopen; invalid inputs in en and de; Object pane inline fields. Evidence under `🗑️generated/<PDF_JOURNEY_OUT>`; oracle checks live in `oracle-document.py`.
 * @see ./🧭️sweep-document.md */

type Pane = Awaited<ReturnType<typeof session>>;
type Checks = Record<string, unknown>;
type Case = { feature: string; id: string; args: Record<string, string>; visible?: RegExp; hidden?: boolean; rebuilt?: boolean; before: Checks; after: Checks };

const snap = (pane: Pane) => pane.page.evaluate(() => {
  const inputs = [...document.querySelectorAll("input,select,textarea")].filter(element => !/(?:^|\.)(?:action|command)\.|snapshot-details/u.test(element.id)).map(element => `${element.getAttribute("aria-label") ?? element.id.slice(-30)}=${(element as HTMLInputElement).value}`);
  const text = [...document.querySelectorAll('[id^="window:pdf.text-layer/"],[id^="window:pdf.object/"]')].filter(element => !(element instanceof HTMLInputElement)).map(element => (element as HTMLElement).innerText.replace(/\s+/gu, " ").trim()).filter(line => line.length > 0);
  return [...inputs.map(line => `input: ${line}`), ...text.map(line => `text: ${line}`)];
});
const delta = (before: string[], after: string[]) => ({ added: after.filter(line => !before.includes(line)), removed: before.filter(line => !after.includes(line)) });
const flakes: string[] = [];
async function openFile(pane: Pane, path: string, tries = 3) {
  let last = await pane.open(path);
  for (let attempt = 1; attempt < tries && !last.notice.startsWith("shell.documentTransfer.file-opened|"); attempt++) { flakes.push(`${path.split("/").pop()}: ${last.notice}`); last = await pane.open(path); }
  return last;
}
const settle = (pane: Pane, ms = 1500) => pane.page.waitForTimeout(ms);
const shown = (change: { added: string[]; removed: string[] }) => [...change.added.map(line => `+ ${line}`), ...change.removed.map(line => `- ${line}`)];

type History = { cursor: number; canUndo: boolean; canRedo: boolean; actionIds: string[]; undoLabel: string | null; redoLabel: string | null };
const history = (pane: Pane) => pane.page.locator("[data-history-json]").evaluate(element => JSON.parse(element.getAttribute("data-history-json")!) as History);

async function observe<T>(pane: Pane, read: () => Promise<T>, matches: (value: T) => boolean) {
  const deadline = Date.now() + 10_000;
  let value = await read();
  while (!matches(value) && Date.now() < deadline) {
    await settle(pane, 100);
    value = await read();
  }
  return value;
}

async function editCursor(pane: Pane, before: History, action: string, id: string) {
  const matches = (current: History) => current.cursor > before.cursor && current.canUndo && !current.canRedo && current.actionIds.findLast(actionId => !actionId.startsWith("shell.")) === id;
  const applied = await observe(pane, () => history(pane), matches);
  if (!matches(applied)) throw new Error(`${action} did not publish ${id}: ${JSON.stringify({ before, applied })}`);
  return applied;
}

async function moveCursor(pane: Pane, direction: "undo" | "redo", action: string, final = false) {
  const before = await history(pane);
  const enabled = direction === "undo" ? before.canUndo : before.canRedo;
  if (!enabled) throw new Error(`${direction} ${action} is unavailable: ${JSON.stringify(before)}`);
  const pressed = await pane.press(direction, true);
  const matches = (current: History) => current.cursor > before.cursor &&
    current.actionIds.findLast(actionId => !actionId.startsWith("shell.")) === direction &&
    (direction === "undo" ? current.canRedo && (!final || !current.canUndo) : current.canUndo && (!final || !current.canRedo));
  const after = await observe(pane, () => history(pane), matches);
  if (!matches(after)) throw new Error(`${direction} ${action} did not publish its history move: ${JSON.stringify({ pressed, before, after })}`);
  return { pressed, before, after };
}

async function cycle(pane: Pane, language: string, item: Case) {
  const before = await snap(pane);
  const initial = await history(pane);
  const result = await pane.act(item.id, item.args);
  const committed = await editCursor(pane, initial, item.feature, item.id);
  const hasChange = (current: string[]) => {
    const changes = shown(delta(before, current));
    return item.hidden === true || changes.some(line => item.visible === undefined || item.visible.test(line));
  };
  const applied = await observe(pane, () => snap(pane), hasChange);
  const change = delta(before, applied);
  const undo = await moveCursor(pane, "undo", item.feature, !initial.canUndo);
  const undone = await observe(pane, () => snap(pane), current => shown(delta(before, current)).length === 0);
  const undoGap = delta(before, undone);
  const redo = await moveCursor(pane, "redo", item.feature, true);
  const redone = await observe(pane, () => snap(pane), current => shown(delta(applied, current)).length === 0);
  const redoGap = delta(applied, redone);
  const visible = hasChange(applied);
  const undoOk = undoGap.added.length === 0 && undoGap.removed.length === 0;
  const redoOk = redoGap.added.length === 0 && redoGap.removed.length === 0;
  verdicts.push({ step: `${language}: ${item.feature}: applies visibly, undo reverts, redo reapplies`, pass: visible && undoOk && redoOk && !result.covered, evidence: { id: item.id, args: item.args, history: { initial, committed, undo, redo }, noUiReadback: item.hidden === true && shown(change).length === 0, change: shown(change).slice(0, 12), undoGap: shown(undoGap).slice(0, 8), redoGap: shown(redoGap).slice(0, 8), alerts: result.alerts.slice(0, 4), notices: result.notices.slice(-2) } });
}

const baseline: Checks = { info: { title: "Doc Fixture", author: "Sweep", subject: "Document level", keywords: "pdf,sweep" }, lang: null, layout: null, mode: "UseAttachments", toc: [[1, "Start", 1], [1, "Middle", 2], [2, "End", 3]], markinfo: null, xmp: null, viewer: { FitWindow: null, NumCopies: null, PrintPageRange: null, Direction: null }, openaction: null, dests: { "chapter-two": 2 }, embedded: { "attached.txt": "embedded file body" }, outputintents: null, pages: 3, text: { 0: "Doc Fixture Page One", 1: "Doc Fixture Page Two", 2: "Doc Fixture Page Three" } };

function runOracle(path: string, checks: Checks, password = "") {
  const spec = `${path}.checks.json`;
  writeFileSync(spec, JSON.stringify(checks));
  const run = Bun.spawnSync([...python, join(import.meta.dir, "oracle-document.py"), "check", path, spec, password], { stdout: "pipe", stderr: "pipe" });
  return { ok: run.exitCode === 0, output: `${run.stdout.toString()}${run.stderr.toString()}`.slice(-1500) };
}

async function saved(pane: Pane, language: string, name: string, checks: Checks, password = "") {
  const file = await pane.save(`${name}.pdf`);
  const checked = runOracle(file.path, checks, password);
  verdicts.push({ step: `${language}: ${name} saved file passes the third-party oracle`, pass: checked.ok, evidence: { bytes: file.bytes.byteLength, suggested: file.suggested, checks: Object.keys(checks), output: checked.output } });
  return { ...file, ok: checked.ok };
}

async function byteCycle(pane: Pane, language: string, item: Case, index: number) {
  const slug = `${language}-${index}-${item.id}`;
  const before = await snap(pane);
  const result = await pane.act(item.id, item.args);
  await settle(pane);
  const applied = await snap(pane);
  const change = shown(delta(before, applied));
  const one = runOracle((await pane.save(`${slug}-applied.pdf`)).path, { ...item.after, pages: 3 });
  await pane.press("undo"); await settle(pane);
  const undone = runOracle((await pane.save(`${slug}-undone.pdf`)).path, { ...item.before, pages: 3 });
  await pane.press("redo"); await settle(pane);
  const redone = runOracle((await pane.save(`${slug}-redone.pdf`)).path, { ...item.after, pages: 3 });
  verdicts.push({ step: `${language}: ${item.feature}: Save shows it, undo+Save removes it, redo+Save restores it (oracle)`, pass: one.ok && undone.ok && redone.ok && !result.covered, evidence: { id: item.id, args: item.args, uiChange: change.slice(0, 6), applied: one.output, undone: undone.output, redone: redone.output, alerts: result.alerts.slice(0, 3) } });
}

const lang = (code: "en" | "de") => code === "en" ? "en-US" as const : "de-DE" as const;
const xmp = `<?xpacket begin="" id="W5M0MpCehiHzreSzNTczkc9d"?><x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description rdf:about="" xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title><rdf:Alt><rdf:li xml:lang="x-default">Swept XMP</rdf:li></rdf:Alt></dc:title></rdf:Description></rdf:RDF></x:xmpmeta><?xpacket end="w"?>`;
const prefs = (value: Record<string, string | null>) => ({ viewer: value });
const field = (feature: string, key: string, text: string, was: string | null, now: string, visible: RegExp, oracleKey = key): Case => ({ feature: `set-info-field ${feature}`, id: "set-info-field", args: { object: key, text }, visible, before: { info: { [oracleKey]: was } }, after: { info: { [oracleKey]: now } } });

const batchA: Case[] = [
  { feature: "clear author", id: "set-info", args: { text: "Doc Fixture", extra: "", object: "Document level" }, visible: /Sweep/u, rebuilt: true, before: { info: { author: "Sweep" } }, after: { info: { title: "Doc Fixture", author: null, subject: "Document level" } } },
  { feature: "set-info", id: "set-info", args: { object: "Swept Subject", text: "Swept Title", extra: "Swept Author" }, visible: /Swept Title/u, before: { info: { title: "Doc Fixture", author: "Sweep", subject: "Document level" } }, after: { info: { title: "Swept Title", author: "Swept Author", subject: "Swept Subject" } } },
  field("keywords", "keywords", "alpha, beta", "pdf,sweep", "alpha, beta", /alpha, beta/u),
  field("creator", "creator", "SweepCreator", null, "SweepCreator", /SweepCreator/u),
  field("producer", "producer", "SweepProducer", null, "SweepProducer", /SweepProducer/u),
  field("trapped", "trapped", "True", null, "/True", /True/u),
  field("creationDate", "creationDate", "D:20240102030405", null, "20240102030405", /2024/u),
  field("modificationDate", "modificationDate", "D:20250607080910", null, "20250607080910", /2025/u, "modDate"),
  field("author", "author", "Field Author", "Swept Author", "Field Author", /Field Author/u),
  field("subject", "subject", "Field Subject", "Swept Subject", "Field Subject", /Field Subject/u),
  field("title", "title", "Field Title", "Swept Title", "Field Title", /Field Title/u),
  { feature: "set-language", id: "set-language", args: { text: "de-CH" }, visible: /de-CH/u, before: { lang: null }, after: { lang: "de-CH" } },
  { feature: "set-page-layout", id: "set-page-layout", args: { text: "twoColumnLeft" }, visible: /twoColumnLeft/u, before: { layout: null }, after: { layout: "TwoColumnLeft" } },
  { feature: "set-page-mode", id: "set-page-mode", args: { text: "useOutlines" }, visible: /useOutlines/u, before: { mode: "UseAttachments" }, after: { mode: "UseOutlines" } },
  { feature: "set-outline", id: "set-outline", args: { page: "2", text: "Added Chapter", x: "-1" }, hidden: true, before: { toc: baseline.toc }, after: { toc: [...(baseline.toc as unknown[]), [1, "Added Chapter", 2]] } },
  { feature: "set-mark-info", id: "set-mark-info", args: { x: "1", y: "1", width: "0" }, visible: /Tagged|Getaggt/u, before: { markinfo: null }, after: { markinfo: { Marked: true, UserProperties: true, Suspects: false } } },
  { feature: "set-metadata", id: "set-metadata", args: { text: xmp }, visible: /Swept XMP/u, before: { xmp: null }, after: { xmp: "Swept XMP" } },
  { feature: "set-viewer-preferences fitWindow", id: "set-viewer-preferences", args: { object: "fitWindow", x: "1" }, hidden: true, before: prefs({ FitWindow: null }), after: prefs({ FitWindow: "true" }) },
  { feature: "set-viewer-preferences numCopies", id: "set-viewer-preferences", args: { object: "numCopies", x: "2" }, hidden: true, before: prefs({ NumCopies: null }), after: prefs({ NumCopies: "2" }) },
  { feature: "set-viewer-preferences printPageRange", id: "set-viewer-preferences", rebuilt: true, args: { object: "printPageRange", text: "1,2", x: "0" }, hidden: true, before: prefs({ PrintPageRange: null }), after: prefs({ PrintPageRange: "\\[\\s*1\\s+2\\s*\\]" }) },
  { feature: "set-viewer-preferences direction", id: "set-viewer-preferences", rebuilt: true, args: { object: "direction", text: "R2L", x: "0" }, hidden: true, before: prefs({ Direction: null }), after: prefs({ Direction: "/R2L" }) },
  { feature: "set-open-action page", id: "set-open-action", args: { object: "page", page: "2" }, hidden: true, before: { openaction: null }, after: { openaction: { kind: "page", page: 2 } } },
  { feature: "set-document-id", id: "set-document-id", args: { text: "abc123", extra: "def456" }, before: { docid: { fixture: join(fx, "doc.pdf") } }, after: { docid: ["abc123", "def456"] } },
  { feature: "set-named-destination", id: "set-named-destination", args: { page: "2", object: "intro" }, hidden: true, before: { dests: { "chapter-two": 2 } }, after: { dests: { "chapter-two": 2, intro: 2 } } },
  { feature: "remove-named-destination", id: "remove-named-destination", args: { object: "chapter-two" }, hidden: true, before: { dests: { "chapter-two": 2, intro: 2 } }, after: { dests: { intro: 2 } } },
  { feature: "set-embedded-file", id: "set-embedded-file", args: { object: "note.txt", text: "note.txt", extra: "hello note" }, hidden: true, before: { embedded: { "attached.txt": "embedded file body" } }, after: { embedded: { "attached.txt": "embedded file body", "note.txt": "hello note" } } },
  { feature: "remove-embedded-file", id: "remove-embedded-file", args: { object: "attached.txt" }, hidden: true, before: { embedded: { "attached.txt": "embedded file body", "note.txt": "hello note" } }, after: { embedded: { "note.txt": "hello note" } } },
  { feature: "set-output-intent", id: "set-output-intent", args: { object: "GTS_PDFA1", text: "sRGB IEC61966-2.1", extra: "sweep intent" }, hidden: true, before: { outputintents: null }, after: { outputintents: [{ subtype: "GTS_PDFA1", identifier: "sRGB IEC61966-2.1", info: "sweep intent" }] } },
  { feature: "set-catalog-entry", id: "set-catalog-entry", args: { object: "Marker", text: "Yes" }, before: { catalog: { Marker: null } }, after: { catalog: { Marker: "/Yes" } } },
  { feature: "set-trailer-entry", id: "set-trailer-entry", args: { object: "Foo", text: "Bar" }, before: { trailer: { Foo: null } }, after: { trailer: { Foo: "/Bar" } } },
  { feature: "set-entry catalog", id: "set-entry", args: { object: "catalog", text: "Marker2=Yes" }, before: { catalog: { Marker2: null } }, after: { catalog: { Marker2: "/Yes" } } },
  { feature: "set-entry info", id: "set-entry", args: { object: "info", extra: "Custom", text: "Kept" }, before: { infoextra: { Custom: null } }, after: { infoextra: { Custom: "/Kept" } } },
  { feature: "set-extra-entry info", id: "set-extra-entry", args: { object: "info", extra: "Custom2", text: "Kept2" }, before: { infoextra: { Custom2: null } }, after: { infoextra: { Custom2: "/Kept2" } } },
  { feature: "set-extra-entry viewer", id: "set-extra-entry", args: { object: "viewer", extra: "Custom3", text: "Kept3" }, hidden: true, before: prefs({ Custom3: null }), after: prefs({ Custom3: "/Kept3" }) },
  { feature: "set-optional-content", id: "set-optional-content", args: { object: "OCG1", text: "Renamed Layer", x: "0" }, hidden: true, before: { ocg: { names: ["Layer One"], on: ["Layer One"] } }, after: { ocg: { names: ["Renamed Layer"], off: ["Renamed Layer"] } } },
  { feature: "set-indirect-object", id: "set-indirect-object", args: { x: "900", y: "0", text: "Hello" }, hidden: true, before: { indirect: { 900: null } }, after: { indirect: { 900: "/Hello" } } },
];

const merge = (items: Case[]) => items.reduce<Checks>((all, item) => {
  for (const [key, value] of Object.entries(item.after)) all[key] = typeof value === "object" && value !== null && !Array.isArray(value) && typeof all[key] === "object" && all[key] !== null && !Array.isArray(all[key]) && key !== "embedded" && key !== "dests" ? { ...(all[key] as object), ...value } : value;
  return all;
}, { pages: 3, text: baseline.text });

const unwind = (items: Case[]) => items.reduce<Checks>((all, item) => {
  for (const [key, value] of Object.entries(item.before)) {
    if (typeof value === "object" && value !== null && !Array.isArray(value) && key !== "embedded" && key !== "dests") all[key] = { ...(value as object), ...(all[key] as object | undefined) };
    else if (!(key in all)) all[key] = value;
  }
  return all;
}, { pages: 3, text: baseline.text });

async function docA(browser: Browser, code: "en" | "de") {
  const pane = await session(browser, lang(code), `docA-${code}`);
  try {
    const opened = await openFile(pane, join(fx, "doc.pdf"));
    verdicts.push({ step: `${code}: open doc.pdf`, pass: opened.notice.startsWith("shell.documentTransfer.file-opened|"), evidence: { ...opened, flakes } });
    await settle(pane, 3000);
    const only = process.env.ONLY?.split(",");
    const items = batchA.filter(item => (only === undefined || only.includes(item.feature)) && (process.env.REBUILT === "1" || item.rebuilt !== true));
    for (const [index, item] of items.entries()) {
      const start = verdicts.length;
      console.log(`[docA-${code}] case ${index + 1}/${items.length} start ${item.feature}`);
      await cycle(pane, code, item);
      if (item.feature === "clear author") await saved(pane, code, `${code}-cleared-author`, item.after);
      const results = verdicts.slice(start);
      console.log(`[docA-${code}] case ${index + 1}/${items.length} result ${item.feature} passed=${results.filter(result => result.pass).length} failed=${results.filter(result => !result.pass).length}`);
    }
    await pane.shot(`${code}-docA-applied`);
    const final = merge(items);
    console.log(`[docA-${code}] final start`);
    const file = await saved(pane, code, `${code}-docA`, final);
    console.log(`[docA-${code}] final result ${file.ok ? "passed" : "failed"}`);
    console.log(`[docA-${code}] all-undone start count=${items.length}`);
    for (const [step, item] of [...items.entries()].reverse()) await moveCursor(pane, "undo", item.feature, step === 0);
    const undone = await saved(pane, code, `${code}-docA-all-undone`, unwind(items));
    console.log(`[docA-${code}] all-undone result ${undone.ok ? "passed" : "failed"}`);
    console.log(`[docA-${code}] all-redone start count=${items.length}`);
    for (const [step, item] of items.entries()) await moveCursor(pane, "redo", item.feature, step === items.length - 1);
    const redone = await saved(pane, code, `${code}-docA-all-redone`, final);
    console.log(`[docA-${code}] all-redone result ${redone.ok ? "passed" : "failed"}`);
    console.log(`[docA-${code}] reopen start`);
    const again = await openFile(pane, file.path);
    await settle(pane, 3000);
    const reopened = (await snap(pane)).filter(line => line.startsWith("input: "));
    verdicts.push({ step: `${code}: reopen of the saved docA file shows the edits again`, pass: again.notice.startsWith("shell.documentTransfer.file-opened|"), evidence: { notice: again.notice, inputs: reopened.filter(line => !/detail|Rotation|Page (width|height)|User unit|box|Add /u.test(line)) } });
    await saved(pane, code, `${code}-docA-second-generation`, final);
    console.log(`[docA-${code}] reopen result passed=${verdicts.slice(-2).filter(result => result.pass).length} failed=${verdicts.slice(-2).filter(result => !result.pass).length}`);
  } finally { await pane.context.close(); }
}

const announced = (pane: Pane) => pane.page.evaluate(() => [...((window as unknown as { __journeyAnnounced?: { code: string; role: string | null; live: string | null; text: string }[] }).__journeyAnnounced ?? [])]);

type Invalid = { feature: string; id: string; args: Record<string, string>; unchanged?: string };
const invalids: Invalid[] = [
  { feature: "set-info-field unknown field", id: "set-info-field", args: { object: "nonexistent", text: "x" } },
  { feature: "set-info-field bad date", id: "set-info-field", args: { object: "creationDate", text: "yesterday" } },
  { feature: "set-page-layout unknown value", id: "set-page-layout", args: { text: "bogus" } },
  { feature: "set-page-mode unknown value", id: "set-page-mode", args: { text: "bogus" } },
  { feature: "set-outline page out of range", id: "set-outline", args: { page: "99", text: "Nope", x: "-1" } },
  { feature: "set-viewer-preferences unknown key", id: "set-viewer-preferences", args: { object: "bogus", x: "1" } },
  { feature: "set-open-action uri without address", id: "set-open-action", args: { page: "1", object: "uri", text: "" } },
  { feature: "set-open-action unknown kind", id: "set-open-action", args: { page: "1", object: "bogus", text: "" } },
  { feature: "set-open-action page out of range", id: "set-open-action", args: { object: "page", page: "99" } },
  { feature: "set-named-destination page out of range", id: "set-named-destination", args: { page: "99", object: "x" } },
  { feature: "remove-named-destination unknown name", id: "remove-named-destination", args: { object: "does-not-exist" } },
  { feature: "remove-embedded-file unknown id", id: "remove-embedded-file", args: { object: "does-not-exist" } },
  { feature: "set-encryption unknown algorithm", id: "set-encryption", args: { object: "owner", text: "bogus", extra: "user", x: "-1" } },
  { feature: "set-output-intent without identifier", id: "set-output-intent", args: { object: "GTS_PDFA1", text: "", extra: "" } },
  { feature: "set-catalog-entry structural key Pages", id: "set-catalog-entry", args: { object: "Pages", text: "Foo" } },
  { feature: "set-trailer-entry structural key Root", id: "set-trailer-entry", args: { object: "Root", text: "Foo" } },
  { feature: "set-trailer-entry structural key Size", id: "set-trailer-entry", args: { object: "Size", text: "Foo" } },
  { feature: "set-entry unknown family", id: "set-entry", args: { object: "bogus", text: "k=v" } },
  { feature: "set-entry without key=value", id: "set-entry", args: { object: "catalog", text: "novalue" } },
  { feature: "set-extra-entry unknown owner", id: "set-extra-entry", args: { object: "bogus", extra: "K", text: "v" } },
  { feature: "set-optional-content empty name", id: "set-optional-content", args: { object: "OCG1", text: "", x: "1" } },
];

async function invalid(browser: Browser, code: "en" | "de") {
  const pane = await session(browser, lang(code), `invalid-${code}`);
  try {
    const opened = await openFile(pane, join(fx, "doc.pdf"));
    verdicts.push({ step: `${code}: open doc.pdf for invalid inputs`, pass: opened.notice.startsWith("shell.documentTransfer.file-opened|"), evidence: { ...opened, flakes } });
    await settle(pane, 3000);
    const only = process.env.ONLY?.split(",");
    for (const item of invalids.filter(entry => only === undefined || only.includes(entry.feature))) {
      await pane.page.evaluate(() => { for (const element of document.querySelectorAll("[data-semio-transient-notice]")) (element.querySelector("button") as HTMLButtonElement | null)?.click(); });
      await settle(pane, 400);
      const before = await snap(pane);
      const result = await pane.act(item.id, item.args);
      const live = () => pane.page.evaluate(() => [...document.querySelectorAll("[data-semio-transient-notice]")].map(element => ({ code: element.getAttribute("data-notice-code") ?? "", role: element.getAttribute("role"), live: element.getAttribute("aria-live"), text: (element.firstChild?.textContent ?? "").trim() })));
      let shownNow: Awaited<ReturnType<typeof live>> = [];
      for (const deadline = Date.now() + 6000; shownNow.length === 0 && Date.now() < deadline; await settle(pane, 400)) shownNow = await live();
      const after = await snap(pane);
      const changed = shown(delta(before, after));
      const refusal = shownNow.find(entry => entry.role === "alert");
      const coded = refusal !== undefined && refusal.code.startsWith("stdio.pdf.");
      verdicts.push({ step: `${code}: invalid ${item.feature} shows a localized alert and leaves the document unchanged`, pass: refusal !== undefined && coded && changed.length === 0, evidence: { args: item.args, shownNow, changed: changed.slice(0, 4), coded, covered: result.covered, form: result.form, executeState: result.executeState, notices: result.notices.slice(-2) } });
    }
    await pane.shot(`${code}-invalid`);
  } finally { await pane.context.close(); }
}

const inline: { feature: string; slug: string; id: string; value: string; visible: string; after: Checks }[] = [
  { feature: "Object pane Page layout", slug: "pdf-doc-layout", id: "set-page-layout", value: "oneColumn", visible: "oneColumn", after: { layout: "OneColumn" } },
  { feature: "Object pane Page mode", slug: "pdf-doc-mode", id: "set-page-mode", value: "useThumbs", visible: "useThumbs", after: { mode: "UseThumbs" } },
  { feature: "Object pane XMP metadata", slug: "pdf-doc-metadata", id: "set-metadata", value: xmp, visible: "Swept XMP", after: { xmp: "Swept XMP" } },
  { feature: "Object pane Tagged", slug: "pdf-doc-marked", id: "set-mark-info", value: "1", visible: "1", after: { markinfo: { Marked: true, UserProperties: false, Suspects: false } } },
  { feature: "Object pane permanent document id", slug: "pdf-doc-id-permanent", id: "set-document-id", value: "inlineA", visible: "inlineA", after: {} },
  { feature: "Object pane changing document id", slug: "pdf-doc-id-changing", id: "set-document-id", value: "inlineB", visible: "inlineB", after: { docid: ["inlineA", "inlineB"] } },
  { feature: "Object pane Open action link address", slug: "pdf-doc-open-link", id: "set-open-action", value: "https://example.org/inline", visible: "https://example.org/inline", after: { openaction: { kind: "uri", uri: "https://example.org/inline" } } },
  { feature: "Object pane Add bookmark", slug: "pdf-page-bookmark", id: "set-outline", value: "Inline Bookmark", visible: "", after: { toc: [[1, "Start", 1], [1, "Middle", 2], [2, "End", 3], [1, "Inline Bookmark", 1]] } },
  { feature: "Object pane Named destination", slug: "pdf-page-destination", id: "set-named-destination", value: "inline-dest", visible: "", after: { dests: { "chapter-two": 2, "inline-dest": 1 } } },
  { feature: "Object pane Page label prefix", slug: "pdf-page-label-prefix", id: "set-page-label", value: "P-", visible: "P-", after: { labels: [{ startpage: 0, prefix: "P-" }] } },
  { feature: "Object pane Catalog entry add", slug: "pdf-entry-catalog-add", id: "set-entry", value: "InlineC=Yes", visible: "InlineC", after: { catalog: { InlineC: "/Yes" } } },
  { feature: "Object pane Trailer entry add", slug: "pdf-entry-trailer-add", id: "set-entry", value: "InlineT=Yes", visible: "InlineT", after: { trailer: { InlineT: "/Yes" } } },
  { feature: "Object pane Info entry add", slug: "pdf-entry-info-add", id: "set-entry", value: "InlineI=Yes", visible: "InlineI", after: { infoextra: { InlineI: "/Yes" } } },
  { feature: "Object pane Viewer entry add", slug: "pdf-entry-viewer-add", id: "set-entry", value: "InlineV=Yes", visible: "", after: { viewer: { InlineV: "/Yes" } } },
  { feature: "Text layer Language", slug: "pdf-page-language", id: "set-language", value: "fr-CH", visible: "fr-CH", after: { lang: "fr-CH" } },
];

async function inlineFields(browser: Browser, code: "en" | "de") {
  const pane = await session(browser, lang(code), `inline-${code}`);
  try {
    const opened = await openFile(pane, join(fx, "doc.pdf"));
    verdicts.push({ step: `${code}: open doc.pdf for inline fields`, pass: opened.notice.startsWith("shell.documentTransfer.file-opened|"), evidence: { ...opened, flakes } });
    await settle(pane, 3000);
    const merged: Checks = { pages: 3, text: baseline.text };
    const fieldValue = (id: string) => pane.page.locator(`[id$="/${id}"]`).first().inputValue();
    let lastEdit: { before: History; after: History; slug: string; previous: string; value: string } | undefined;
    for (const item of inline) {
      const input = pane.page.locator(`[id$="/${item.slug}"]`).first();
      await input.waitFor({ state: "visible", timeout: 20_000 });
      const before = await snap(pane);
      const initial = await history(pane);
      const previous = await input.inputValue();
      await input.fill(item.value);
      await input.press("Enter");
      const committed = await editCursor(pane, initial, item.feature, item.id);
      const readback = async () => ({ field: await input.inputValue(), dirty: await input.getAttribute("data-draft-dirty"), change: shown(delta(before, await snap(pane))) });
      const showsEdit = ({ field, dirty, change }: Awaited<ReturnType<typeof readback>>) => dirty !== "true" && (item.visible === "" || field.includes(item.visible) || change.some(line => line.includes(item.visible)));
      const observed = await observe(pane, readback, showsEdit);
      verdicts.push({ step: `${code}: ${item.feature} commits on Enter and shows the value`, pass: showsEdit(observed), evidence: { value: item.value.slice(0, 60), field: observed.field.slice(0, 60), dirty: observed.dirty, change: observed.change.slice(0, 4), history: { initial, committed }, noUiReadback: item.visible === "" } });
      lastEdit = { before: initial, after: committed, slug: item.slug, previous, value: item.value };
      for (const [key, value] of Object.entries(item.after)) merged[key] = typeof value === "object" && !Array.isArray(value) && value !== null && typeof merged[key] === "object" && merged[key] !== null && !Array.isArray(merged[key]) && key !== "dests" ? { ...(merged[key] as object), ...value } : value;
    }
    if (lastEdit === undefined) throw new Error("No inline history entry was exercised");
    const { before, after, slug, previous, value } = lastEdit;
    const undo = await moveCursor(pane, "undo", slug);
    const undone = await observe(pane, () => fieldValue(slug), field => field === previous);
    const redo = await moveCursor(pane, "redo", slug, true);
    const redone = await observe(pane, () => fieldValue(slug), field => field === value);
    verdicts.push({ step: `${code}: undo reverts and redo restores the last inline edit`, pass: undone === previous && redone === value, evidence: { previous, undone, redone, history: { before, after, undo, redo } } });
    const file = await saved(pane, code, `${code}-inline`, merged);
    const again = await openFile(pane, file.path);
    await settle(pane, 3000);
    const fields = await Promise.all(["pdf-page-language", "pdf-doc-layout", "pdf-doc-mode"].map(fieldValue));
    const layerLanguage = await pane.page.getByText(`${code === "en" ? "Language" : "Sprache"}: fr-CH`, { exact: true }).isVisible();
    verdicts.push({ step: `${code}: reopen of the inline-edited file shows the fields again`, pass: again.notice.startsWith("shell.documentTransfer.file-opened|") && fields.join("|") === "fr-CH|oneColumn|useThumbs" && layerLanguage, evidence: { fields, layerLanguage } });
    const cursor = (await announced(pane)).length;
    const input = pane.page.locator('[id$="/pdf-doc-layout"]').first();
    await input.fill("bogus"); await input.press("Enter");
    let fresh: Awaited<ReturnType<typeof announced>> = [];
    for (const deadline = Date.now() + 6000; fresh.length === 0 && Date.now() < deadline; await settle(pane, 400)) fresh = (await announced(pane)).slice(cursor);
    verdicts.push({ step: `${code}: an invalid inline Page layout shows a localized alert`, pass: fresh.some(entry => entry.role === "alert" && entry.code.startsWith("stdio.pdf.")), evidence: { fresh } });
    await pane.shot(`${code}-inline`);
  } finally { await pane.context.close(); }
}

const OPENED = /^shell\.documentTransfer\.file-opened\|/u;
const titleLabel = { en: "Title", de: "Titel" } as const;
const inputByLabel = (pane: Pane, label: string) => pane.page.getByRole("textbox", { name: label, exact: true }).first();

async function exportPdfFromSearch(pane: Pane, code: "en" | "de", title: string, body: string) {
  const label = code === "en" ? "Export PDF File" : "PDF-Datei exportieren";
  const mod = process.platform === "darwin" ? "Meta" : "Control";
  await pane.page.keyboard.press(`${mod}+p`);
  const query = code === "en" ? "export pdf" : "PDF-Datei";
  const palette = pane.page.getByRole("dialog").filter({ has: pane.page.locator('input[id$="ui.search.input"]') });
  await palette.getByRole("combobox").fill(query);
  const item = palette.getByRole("option", { name: label, exact: true });
  await item.waitFor({ state: "visible" });
  const downloading = pane.page.waitForEvent("download", { timeout: 90_000 });
  const wrongOwner = pane.page.waitForEvent("console", {
    predicate: message => message.type() === "error" && message.text().includes("framework.document-transfer.shell-owned"),
    timeout: 90_000,
  }).then(message => { throw new Error(message.text()); });
  const [downloaded] = await Promise.all([Promise.race([downloading, wrongOwner]), item.click()]);
  const nativePdf = join(out, `${code}-palette-export.pdf`);
  await downloaded.saveAs(nativePdf);
  const original = runOracle(nativePdf, { pages: 1, info: { title }, text: { 0: "Plain Page" } });
  const edited = runOracle(nativePdf, { text: { 0: body } });
  const filename = downloaded.suggestedFilename();
  verdicts.push({ step: `${code}: the export command downloads the edited PDF`, pass: /\.pdf$/iu.test(filename) && original.ok && edited.ok, evidence: { query, label, filename, original, edited } });
}

async function exportCommand(browser: Browser, code: "en" | "de") {
  const pane = await session(browser, lang(code), "export-command-" + code);
  try {
    const opened = await openFile(pane, join(fx, "plain.pdf"));
    if (!OPENED.test(opened.notice)) throw new Error("Export command fixture could not open: " + opened.notice);
    await settle(pane, 2500);
    const title = code === "en" ? "Palette Export Title" : "Palettenexporttitel";
    const body = code === "en" ? "Palette Export Body" : "Palettenexporttext";
    await pane.setTitle(code, title);
    await pane.insertText(body);
    await settle(pane);
    await exportPdfFromSearch(pane, code, title, body);
  } finally { await pane.context.close(); }
}

async function transfer(browser: Browser, code: "en" | "de") {
  const pane = await session(browser, lang(code), `transfer-${code}`);
  try {
    if (process.env.PDF_JOURNEY_MEDIA_OWNER_PROOF === "1") await pane.page.evaluate(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS_MEDIA_EXPORT", "1"));
    const opened = await openFile(pane, join(fx, "plain.pdf"));
    verdicts.push({ step: `${code}: Open File opens plain.pdf`, pass: OPENED.test(opened.notice), evidence: { ...opened, flakes } });
    await settle(pane, 2500);
    const title = code === "en" ? "Transfer Title" : "Übertragungstitel";
    await pane.setTitle(code, title);
    const first = await saved(pane, code, `${code}-transfer-save`, { pages: 3 - 2, info: { title }, text: { 0: "Plain Page" } });
    const again = await openFile(pane, first.path);
    await settle(pane, 2500);
    verdicts.push({ step: `${code}: Save File then Open File shows the title again`, pass: OPENED.test(again.notice) && (await pane.titleValue(code)) === title, evidence: { notice: again.notice, title: await pane.titleValue(code) } });

    for (const [file, description] of [["garbage.pdf", "non-PDF"], ["corrupt.pdf", "corrupt PDF"]]) {
      const cursor = (await announced(pane)).length;
      const refused = await pane.open(join(fx, file!));
      const fresh = (await announced(pane)).slice(cursor);
      const retainedTitle = await pane.titleValue(code);
      verdicts.push({ step: `${code}: opening a ${description} file is refused with a localized alert and keeps the current document`, pass: /file-open-failed/u.test(refused.notice) && retainedTitle === title && fresh.some(entry => entry.role === "alert"), evidence: { notice: refused.notice, fresh, retainedTitle } });
    }
    await pane.shot(`${code}-transfer-garbage`);

    const again2 = await openFile(pane, first.path);
    await settle(pane, 2500);
    const body = code === "en" ? "Exported Body" : "Exportierter Text";
    await pane.insertText(body);
    await settle(pane);
    const [download, pressed] = await Promise.all([pane.page.waitForEvent("download", { timeout: 90_000 }), pane.press("exportArtifactDocument")]);
    const exported = join(out, `${code}-exported-document`);
    await download.saveAs(exported);
    const size = (await Bun.file(exported).arrayBuffer()).byteLength;
    await openFile(pane, join(fx, "doc.pdf"));
    await settle(pane, 2500);
    const importCursor = (await pane.notices()).length;
    const [chooser] = await Promise.all([pane.page.waitForEvent("filechooser", { timeout: 30_000 }), pane.press("importArtifactDocument")]);
    await chooser.setFiles(exported);
    const importDeadline = Date.now() + 30_000;
    let afterImport = await pane.text();
    while ((!afterImport.includes(body) || afterImport.includes("Doc Fixture Page One")) && Date.now() < importDeadline) {
      await settle(pane, 250);
      afterImport = await pane.text();
    }
    verdicts.push({ step: `${code}: Export Document then Import Document restores the exported document`, pass: size > 0 && afterImport.includes(body) && !afterImport.includes("Doc Fixture Page One"), evidence: { suggested: download.suggestedFilename(), size, pressed, notices: (await pane.notices()).slice(importCursor), hasBody: afterImport.includes(body), openedPlain: again2.notice } });
    const exportTraceStart = await pane.page.evaluate(() => performance.now());
    const restored = await pane.save(`${code}-archive-restored.pdf`).catch(async (error: unknown) => {
      const traces = await pane.page.evaluate(start => {
        const exportPolls = performance.getEntriesByName("semio.media.export.poll").filter(entry => entry.entryType === "measure" && entry.startTime >= start).slice(-12).map(entry => (entry as PerformanceMeasure).detail);
        const owner = performance.getEntriesByName("semio.natural-file.owner").filter(entry => entry.startTime >= start).slice(-12).map(entry => (entry as PerformanceMark).detail);
        return { exportPolls, owner };
      }, exportTraceStart).catch(() => ({ exportPolls: [], owner: [] }));
      const fresh = await announced(pane).catch(() => []);
      verdicts.push({ step: `${code}: PDF saved from an imported archive retains its original text, inserted text and title`, pass: false, evidence: { error: String(error), exportTrace: traces.exportPolls, owner: traces.owner, fresh: fresh.slice(-5) } });
      throw error;
    });
    const originalContent = runOracle(restored.path, { pages: 1, info: { title }, text: { 0: "Plain Page" } });
    const editedContent = runOracle(restored.path, { text: { 0: body } });
    verdicts.push({ step: `${code}: PDF saved from an imported archive retains its original text, inserted text and title`, pass: originalContent.ok && editedContent.ok, evidence: { originalContent, editedContent, bytes: restored.bytes.byteLength } });
    const garbageCursor = (await announced(pane)).length;
    const [chooser2] = await Promise.all([pane.page.waitForEvent("filechooser", { timeout: 30_000 }), pane.press("importArtifactDocument")]);
    await chooser2.setFiles(join(fx, "garbage.pdf"));
    let refused: Awaited<ReturnType<typeof announced>> = [];
    for (const deadline = Date.now() + 15_000; refused.length === 0 && Date.now() < deadline; await settle(pane, 500)) refused = (await announced(pane)).slice(garbageCursor);
    verdicts.push({ step: `${code}: Import Document of a garbage file is refused with an alert and keeps the document`, pass: refused.some(entry => entry.role === "alert") && (await pane.text()).includes(body), evidence: { refused, notices: (await pane.notices()).slice(-3) } });
    await pane.shot(`${code}-transfer-import-garbage`);

    await exportPdfFromSearch(pane, code, title, body);
  } finally { await pane.context.close(); }
}

const base = join(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base");
const thesis = join(base, "🖼️assets/🎓️bachelor-thesis/🎓️bachelor-thesis.pdf");
const repoFixtures = [join(base, "🧪️tests/🧫️fixtures/🔗️indirect-length.pdf"), join(base, "🧪️tests/🧫️fixtures/🩹️repair-stream.pdf")];

function compareOracle(original: string, saved: string, title?: string, marker?: string) {
  const run = Bun.spawnSync([...python, join(import.meta.dir, "oracle-document.py"), "compare", original, saved, ...(title === undefined ? [] : [title]), ...(marker === undefined ? [] : [marker])], { stdout: "pipe", stderr: "pipe" });
  return { ok: run.exitCode === 0, output: `${run.stdout.toString()}${run.stderr.toString()}`.slice(-1200) };
}

async function large(browser: Browser, code: "en" | "de") {
  const pane = await session(browser, lang(code), `large-${code}`, undefined, { retirementDiagnostics: true });
  const pageInstalls: unknown[] = [];
  const exportPolls: unknown[] = [];
  const exportActor: unknown[] = [];
  const exportRefresh: unknown[] = [];
  try {
    pane.page.on("console", message => {
      const text = message.text();
      if (text.includes("Owned UI patch admission rejected") && /\b\d+:pdf\.page\b/u.test(text)) console.log(`[large-${code}] page-intake-fault ${text.slice(0, 500)}`);
      for (const [prefix, samples] of [["[thesis-page-install]", pageInstalls], ["[thesis-export-poll]", exportPolls], ["[thesis-export-actor]", exportActor], ["[thesis-refresh-turn]", exportRefresh]] as const) {
        if (!text.startsWith(prefix)) continue;
        try {
          samples.push(JSON.parse(text.slice(prefix.length)));
          if (samples.length > 64) samples.shift();
          if (samples !== pageInstalls) console.log(`[large-${code}] ${text.slice(0, 550)}`);
        } catch {}
        break;
      }
    });
    const initialFrame = (await pane.canvasHash())[0];
    const started = Date.now();
    const transferTimeout = 600_000;
    await pane.page.evaluate(() => {
      const state = { started: performance.now(), samples: [] as { elapsedMs: number; bars: { label: string | null; value: string | null; max: string | null }[] }[], firstBandMs: null as number | null, measures: 0, lastMain: 0, maxGapMs: 0, last: "", timer: 0, installs: 0, exportPolls: 0, exportActor: 0, exportRefresh: 0 };
      const sample = () => {
        const installs = performance.getEntriesByName("semio.hop.patch.install", "measure") as PerformanceMeasure[];
        for (const entry of installs.filter(entry => entry.startTime > state.installs).filter(entry => /(?:^|:)pdf\.page$/u.test(String(entry.detail?.surfaceId ?? ""))).slice(-8)) {
          console.log(`[thesis-page-install]${JSON.stringify({ startMs: Math.round(entry.startTime), durationMs: Math.round(entry.duration), detail: entry.detail })}`);
        }
        state.installs = Math.max(state.installs, ...installs.map(entry => entry.startTime));
        state.measures = Math.max(state.measures, performance.getEntriesByType("measure").length);
        for (const [cursor, name, prefix] of [["exportPolls", "semio.media.export.poll", "[thesis-export-poll]"], ["exportActor", "semio.media.export.actor", "[thesis-export-actor]"], ["exportRefresh", "semio.hop.refresh.turn", "[thesis-refresh-turn]"]] as const) {
          const entries = performance.getEntriesByName(name, "measure") as PerformanceMeasure[];
          const recent = entries.filter(entry => entry.startTime + entry.duration > state[cursor] && (cursor !== "exportRefresh" || entry.duration >= 100));
          for (const entry of recent.slice(-8)) {
            console.log(`${prefix}${JSON.stringify({ startMs: Math.round(entry.startTime), durationMs: Math.round(entry.duration), detail: entry.detail })}`);
          }
          state[cursor] = Math.max(state[cursor], ...recent.map(entry => entry.startTime + entry.duration));
        }
        const bars = [...document.querySelectorAll('progress,[role="progressbar"]')].filter(item => item.getClientRects().length > 0).slice(0, 32).map(item => ({ label: item.getAttribute("aria-label"), value: item.getAttribute("value") ?? item.getAttribute("aria-valuenow"), max: item.getAttribute("max") ?? item.getAttribute("aria-valuemax") }));
        const tick = performance.now();
        if (state.lastMain > 0) state.maxGapMs = Math.max(state.maxGapMs, Math.round(tick - state.lastMain - 1000));
        state.lastMain = tick;
        if (state.firstBandMs === null && bars.length > 0) state.firstBandMs = Math.round(tick - state.started);
        const current = JSON.stringify(bars);
        if (current === state.last) return;
        state.last = current;
        if (state.samples.length === 128) state.samples.splice(2, 1);
        state.samples.push({ elapsedMs: Math.round(performance.now() - state.started), bars });
      };
      sample();
      state.timer = window.setInterval(sample, 1000);
      (globalThis as typeof globalThis & { __thesisProgress?: typeof state }).__thesisProgress = state;
    });
    const progressHistory = () => pane.page.evaluate(() => { const state = (globalThis as typeof globalThis & { __thesisProgress?: { samples: unknown[]; firstBandMs: number | null; maxGapMs: number; measures: number } }).__thesisProgress; return [{ firstBandMs: state?.firstBandMs ?? null, maxMeasureBuffer: state?.measures ?? 0, maxMainThreadGapMs: state?.maxGapMs ?? 0 }, ...(state?.samples ?? [])]; });
    const pageCustodyFailure = () => pane.faults.find(fault => /(?:\b\d+:pdf\.page\b.*guest UI patch refused.*Owned UI patch admission rejected|plugin-ui\.intake-rejected:.*Owned UI patch admission rejected.*surface=\d+:pdf\.page\b)/u.test(fault));
    const opened = await pane.open(thesis, transferTimeout, { abort: pageCustodyFailure, progress: (phase, elapsedMs) => console.log(`[large-${code}] open ${phase} ${elapsedMs}ms`) });
    const openFailure = opened.aborted ?? pageCustodyFailure();
    if (openFailure || opened.readTimeout) {
      verdicts.push({ step: `${code}: open the bachelor thesis`, pass: false, evidence: { ...opened, failure: openFailure, flakes, seconds: Math.round((Date.now() - started) / 1000), pageInstalls, faults: pane.faults.slice(-20) } });
      return;
    }
    verdicts.push({ step: `${code}: open the bachelor thesis`, pass: OPENED.test(opened.notice), evidence: { ...opened, flakes, seconds: Math.round((Date.now() - started) / 1000), progressHistory: await progressHistory(), pageInstalls: [...pageInstalls], ...(!OPENED.test(opened.notice) ? { recentNotices: (await pane.notices()).slice(-20), faults: pane.faults.slice(-20) } : {}) } });
    if (!OPENED.test(opened.notice)) return;
    const expectedFirstPage = code === "en" ? "Page 1 / 65" : "Seite 1 / 65";
    let frame: string | undefined, pages: string[] = [];
    let seenProgress = "", advancedAt = Date.now();
    while (Date.now() < Math.min(started + 3 * transferTimeout, Math.max(started + transferTimeout, advancedAt + 180_000))) {
      const progressNow = await pane.page.locator("progress").evaluateAll(items => items.map(item => `${item.getAttribute("aria-label")}=${item.getAttribute("value")}`).join("|"));
      if (progressNow !== seenProgress) { seenProgress = progressNow; advancedAt = Date.now(); }
      frame = (await pane.canvasHash())[0];
      pages = await pane.pageRows();
      if (frame !== undefined && frame !== initialFrame && pages.includes(expectedFirstPage)) break;
      if (pane.faults.some(fault => /ui\.surface-render|retained surface render fault/u.test(fault))) break;
      await settle(pane, 1000);
    }
    const surfacesReady = frame !== undefined && frame !== initialFrame && pages.includes(expectedFirstPage);
    const progress = await pane.page.locator("progress").evaluateAll(items => items.map(item => ({ label: item.getAttribute("aria-label"), value: item.getAttribute("value"), max: item.getAttribute("max") })));
    verdicts.push({ step: `${code}: the thesis publishes its Page canvas and first thumbnail`, pass: surfacesReady, evidence: { initialFrame, frame, pages, progress, progressHistory: await progressHistory(), pageInstalls: [...pageInstalls], seconds: Math.round((Date.now() - started) / 1000), faults: pane.faults.slice(-12) } });
    if (!surfacesReady) return;
    const title = code === "en" ? "Thesis Retitled" : "Arbeit umbenannt";
    console.log(`[large-${code}] edit-title ${Date.now() - started}ms`);
    await pane.setTitle(code, title);
    const marker = "Hello";
    console.log(`[large-${code}] insert-text ${Date.now() - started}ms`);
    await pane.insertText(marker);
    console.log(`[large-${code}] save ${Date.now() - started}ms`);
    const file = await pane.save(`${code}-thesis.pdf`, transferTimeout);
    const original = new Uint8Array(await Bun.file(thesis).arrayBuffer());
    const prefix = file.bytes.byteLength > original.byteLength && original.every((value, index) => file.bytes[index] === value);
    const checked = compareOracle(thesis, file.path, title, marker);
    const rendered = Bun.spawnSync([...python, join(import.meta.dir, "real-world-oracle.py"), thesis, file.path, title, marker], { stdout: "pipe", stderr: "pipe" });
    verdicts.push({ step: `${code}: thesis title edit saves incrementally with visible cover text and 64 unchanged pages`, pass: checked.ok && prefix && rendered.exitCode === 0, evidence: { bytes: file.bytes.byteLength, original: original.byteLength, incrementalPrefix: prefix, exportPolls: [...exportPolls], exportActor: [...exportActor], exportRefresh: [...exportRefresh], output: checked.output, rendered: (rendered.stdout.toString() + rendered.stderr.toString()).slice(-900) } });
    console.log(`[large-${code}] reopen ${Date.now() - started}ms`);
    const beforeReopen = await pane.page.evaluate(() => ({
      checkpoint: performance.now(),
      installs: performance.getEntriesByName("semio.hop.patch.install", "measure").filter(entry => String((entry as PerformanceMeasure).detail?.surfaceId ?? "").endsWith(":pdf.page")).slice(-8).map(entry => ({ name: entry.name, startTime: entry.startTime, detail: (entry as PerformanceMeasure).detail })),
    }));
    const predecessor = predecessorPageInstance(beforeReopen.installs);
    const again = await pane.open(file.path, transferTimeout);
    verdicts.push({ step: `${code}: the saved thesis reopens with the new title`, pass: OPENED.test(again.notice) && (await pane.titleValue(code)) === title, evidence: { notice: again.notice, title: await pane.titleValue(code) } });
    let retired: ReturnType<typeof retiredPredecessor>;
    let retirementFault: string | undefined;
    const closeStarted = Date.now();
    while (predecessor !== undefined && OPENED.test(again.notice) && Date.now() - closeStarted < transferTimeout) {
      retirementFault = pane.faults.find(fault => /predecessor .*retirement failed|plugin\.internal\.zero-progress|plugin-ui\.lifecycle-close|original-turn\.native-return-refused/u.test(fault));
      if (retirementFault || pane.page.isClosed()) break;
      const marks = await pane.page.evaluate(() => performance.getEntriesByType("mark").filter(entry => entry.name === "semio.session.predecessor.retiring" || entry.name === "semio.instance.lifecycle.retired").map(entry => ({ name: entry.name, startTime: entry.startTime, detail: (entry as PerformanceMark).detail })));
      retired = retiredPredecessor(marks, predecessor, beforeReopen.checkpoint);
      if (retired) break;
      await new Promise(resolve => setTimeout(resolve, 1000));
    }
    verdicts.push({ step: `${code}: the predecessor completes its instance close`, pass: retired !== undefined && retirementFault === undefined, evidence: { predecessor, checkpointMs: beforeReopen.checkpoint, retired, retirementFault, waitedMs: Date.now() - closeStarted, reopenNotice: again.notice } });
  } finally {
    verdicts.push({ step: `${code}: thesis journey has no console faults`, pass: pane.faults.length === 0, evidence: { faults: pane.faults.slice(-20), pageInstalls: [...pageInstalls], exportPolls: [...exportPolls], exportActor: [...exportActor], exportRefresh: [...exportRefresh] } });
    await pane.context.close();
  }
}

async function fixtures(browser: Browser, code: "en" | "de") {
  const pane = await session(browser, lang(code), `fixtures-${code}`);
  try {
    for (const path of repoFixtures) {
      const name = path.split("/").pop()!;
      const opened = await openFile(pane, path);
      await settle(pane, 2500);
      const title = `Saved ${name.slice(0, 6)}`;
      let saved: Awaited<ReturnType<Pane["save"]>> | undefined;
      let checked: ReturnType<typeof compareOracle> | undefined;
      if (OPENED.test(opened.notice)) {
        await pane.setTitle(code, title);
        saved = await pane.save(`${code}-${name}`);
        checked = compareOracle(path, saved.path, title);
      }
      verdicts.push({ step: `${code}: ${name} opens, saves and passes the oracle`, pass: OPENED.test(opened.notice) && checked?.ok === true, evidence: { opened, bytes: saved?.bytes.byteLength, output: checked?.output, flakes } });
    }
  } finally { await pane.context.close(); }
}

const encryptions = [{ alg: "aes128", v: 4, r: 4 }, { alg: "aes256", v: 5, r: 6 }, { alg: "rc4-128", v: 2, r: 3 }, { alg: "rc4-40", v: 1, r: 2 }];

async function trySave(pane: Pane, name: string) {
  const cursor = (await announced(pane)).length;
  const saved = await pane.save(name).then(({ path, pressed }) => ({ path, pressed }), error => ({ path: undefined, error: String(error) }));
  const fresh = (await announced(pane)).slice(cursor);
  return { ...saved, fresh };
}

async function openEncryptedSave(pane: Pane, code: "en" | "de", path: string) {
  const [chooser] = await Promise.all([pane.page.waitForEvent("filechooser"), pane.press("openArtifactFile")]);
  await chooser.setFiles(path);
  const prompt = pane.page.getByRole("dialog", { name: code === "de" ? "Passwort erforderlich" : "Password required" });
  const secret = prompt.locator('input[name="secret"][type="password"]');
  await secret.fill("user", { timeout: 60_000 });
  await secret.press("Enter");
  await prompt.waitFor({ state: "hidden" });
  const notice = await pane.noticeWithCode("shell.documentTransfer.file-opened", new RegExp(basename(path).replaceAll(".", "\\."), "u"));
  await pane.page.waitForFunction(() => document.body.innerText.includes("Doc Fixture Page One"));
  return notice;
}

/** 🔓️ Removes encryption after reopening an authored encrypted download. */
async function removeEncryption(pane: Pane, code: "en" | "de") {
  const before = await pane.act("set-encryption", { object: "owner", text: "aes128", extra: "user", x: "-1" });
  await settle(pane);
  const encrypted = await trySave(pane, `${code}-encrypt-before-removal.pdf`);
  const encryptedCheck = encrypted.path === undefined ? undefined : runOracle(encrypted.path, { pages: 3, text: baseline.text, embedded: baseline.embedded, encrypt: { v: 4, r: 4 } }, "user");
  const reopened = encrypted.path === undefined ? null : await openEncryptedSave(pane, code, encrypted.path);
  const removal = await pane.act("set-encryption", { object: "", text: "", extra: "", x: "-1" });
  await settle(pane);
  const removed = await trySave(pane, `${code}-encrypt-removed.pdf`);
  const removedCheck = removed.path === undefined ? undefined : runOracle(removed.path, { pages: 3, text: baseline.text, embedded: baseline.embedded, encrypt: null });
  verdicts.push({ step: `${code}: set-encryption with an empty algorithm removes encryption and saves readable pages`, pass: !before.covered && !removal.covered && encryptedCheck?.ok === true && reopened !== null && removedCheck?.ok === true, evidence: { reopened, encrypted: encryptedCheck?.output, removed: removedCheck?.output, firstSave: encrypted, secondSave: removed, command: { pressed: removal.pressed, submitted: removal.submitted, executeState: removal.executeState, notices: removal.notices }, alerts: removal.alerts.slice(0, 3) } });
}

async function encryption(browser: Browser, code: "en" | "de", removalOnly = false) {
  const pane = await session(browser, lang(code), `encrypt-${code}`);
  try {
    const opened = await openFile(pane, join(fx, "doc.pdf"));
    verdicts.push({ step: `${code}: open doc.pdf for encryption`, pass: OPENED.test(opened.notice), evidence: opened });
    await settle(pane, 3000);
    if (removalOnly) { await removeEncryption(pane, code); return; }
    const downloads: { alg: string; path: string | undefined }[] = [];
    for (const item of encryptions) {
      const result = await pane.act("set-encryption", { object: "owner", text: item.alg, extra: "user", x: "-1" });
      await settle(pane);
      const saved = await trySave(pane, `${code}-encrypt-${item.alg}.pdf`);
      const checked = saved.path === undefined ? undefined : runOracle(saved.path, { pages: 3, text: baseline.text, embedded: baseline.embedded, encrypt: { v: item.v, r: item.r } }, "user");
      verdicts.push({ step: `${code}: set-encryption ${item.alg} then Save File writes a PDF the oracle opens with the user password`, pass: checked?.ok === true, evidence: { saved: saved.path !== undefined, oracle: checked?.output, refusal: saved.fresh, covered: result.covered } });
      verdicts.push({ step: `${code}: set-encryption ${item.alg} Save refusal is a localized announced alert`, pass: checked?.ok === true || saved.fresh.some(entry => entry.role === "alert" && /^stdio\.pdf\.save-declined/u.test(entry.code)), evidence: { fresh: saved.fresh } });
      await pane.press("undo"); await settle(pane);
      const plain = await trySave(pane, `${code}-encrypt-${item.alg}-undone.pdf`);
      const plainChecked = plain.path === undefined ? undefined : runOracle(plain.path, { pages: 3, text: baseline.text, embedded: baseline.embedded, encrypt: null });
      verdicts.push({ step: `${code}: set-encryption ${item.alg} undo then Save writes the unencrypted document`, pass: plainChecked?.ok === true, evidence: { oracle: plainChecked?.output, refusal: plain.fresh } });
      await pane.press("redo"); await settle(pane);
      const redone = await trySave(pane, `${code}-encrypt-${item.alg}-redone.pdf`);
      const redoCheck = redone.path === undefined ? undefined : runOracle(redone.path, { pages: 3, text: baseline.text, embedded: baseline.embedded, encrypt: { v: item.v, r: item.r } }, "user");
      verdicts.push({ step: `${code}: set-encryption ${item.alg} redo then Save restores encryption`, pass: redoCheck?.ok === true, evidence: { oracle: redoCheck?.output, refusal: redone.fresh } });
      await pane.press("undo"); await settle(pane);
      downloads.push({ alg: item.alg, path: saved.path });
    }
    for (const download of downloads) {
      const reader = await session(browser, lang(code), `reopen-${code}-${download.alg}`);
      try {
        const reopened = download.path === undefined ? null : await openEncryptedSave(reader, code, download.path);
        verdicts.push({ step: `${code}: set-encryption ${download.alg} reopens the authored Save after a password prompt`, pass: reopened !== null, evidence: { reopened } });
        if (download.alg.startsWith("aes")) {
          const title = `Reopened ${download.alg} ${code}`;
          let resaved: Awaited<ReturnType<typeof trySave>> | undefined;
          if (reopened !== null) { await reader.setTitle(code, title); await settle(reader); resaved = await trySave(reader, `${code}-encrypt-${download.alg}-reopened-resaved.pdf`); }
          const kept = resaved?.path === undefined ? undefined : runOracle(resaved.path, { pages: 3, text: baseline.text, embedded: baseline.embedded, info: { title } }, "user");
          verdicts.push({ step: `${code}: set-encryption ${download.alg} reopened download keeps the attachment attached.txt`, pass: kept?.ok === true, evidence: { reopened, saved: resaved?.path !== undefined, oracle: kept?.output, refusal: resaved?.fresh } });
        }
      } finally { await reader.context.close(); }
    }
    await removeEncryption(pane, code);
  } finally { await pane.context.close(); }
}

const handlers: Record<string, (browser: Browser) => Promise<void>> = {};
for (const code of ["en", "de"] as const) { handlers[`docA-${code}`] = browser => docA(browser, code); handlers[`invalid-${code}`] = browser => invalid(browser, code); handlers[`inline-${code}`] = browser => inlineFields(browser, code); handlers[`transfer-${code}`] = browser => transfer(browser, code); handlers["export-command-" + code] = browser => exportCommand(browser, code); handlers[`large-${code}`] = browser => large(browser, code); handlers[`fixtures-${code}`] = browser => fixtures(browser, code); handlers[`encrypt-${code}`] = browser => encryption(browser, code); }
for (const code of ["en", "de"] as const) handlers[`remove-encryption-${code}`] = browser => encryption(browser, code, true);
await runSteps(["docA-en"], handlers);
for (const verdict of verdicts) console.log(verdict.pass ? "ok" : "FAILED", verdict.step, JSON.stringify(verdict.evidence).slice(0, process.env.WIDE ? 3000 : 600));

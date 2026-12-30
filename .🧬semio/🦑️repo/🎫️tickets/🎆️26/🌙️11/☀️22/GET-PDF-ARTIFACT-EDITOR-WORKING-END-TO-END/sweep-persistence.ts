import type { Browser, Page } from "playwright";
import { join } from "node:path";
import { consoleVerdict, labels as kit, oracle as kitOracle, reload, runSteps, session, verdicts } from "./journey-kit.ts";
import { build, folder, oracle } from "./wave3-fixtures.ts";
import labels from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/💽️browser-documents/🗣️labels/🔣️.json";

/** 💽️ Sweep of the browser persistence of a built site without a server, in English and German: an edit survives a reload, a second file leaves the first reachable, a stored document is deleted only after confirmation, two tabs never lose an edit and the stale one says so, a corrupt stored archive starts an empty document with a notice, and a local file opens.
 * Stored state is read from the site's IndexedDB; contents from saved files (pymupdf and pypdf). Needs a build whose data folder is `browser:data` (a static site), not the dev server.
 * Usage: `PDF_PANE_URL=<static site> PDF_JOURNEY_OUT=<name> repo <this file> [<flow>-<en|de> ...]` from the repo root.
 * @see ./wave3-oracle.py */
type Language = "en" | "de";
const labels_ = { en: kit.en.title, de: kit.de.title };
type Pane = Awaited<ReturnType<typeof session>>;
await build();
const a = join(folder, "persist-a.pdf"), b = join(folder, "persist-b.pdf");
const locale = (language: Language) => language === "en" ? "en-US" as const : "de-DE" as const;
const verdict = (language: Language, step: string, pass: boolean, evidence: Record<string, unknown>) => verdicts.push({ step: `${language}: ${step}`, pass, evidence });

/** 🗄️ Every stored record as key to length and digest; `null` while the site has no database. */
const stored = (page: Page) => page.evaluate(async () => {
  if (!(await indexedDB.databases()).some(database => database.name === "semio.backbone")) return null;
  const database = await new Promise<IDBDatabase>((resolve, reject) => { const request = indexedDB.open("semio.backbone"); request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); });
  const request = <T>(wanted: IDBRequest<T>) => new Promise<T>(resolve => { wanted.onsuccess = () => resolve(wanted.result); });
  const store = database.transaction("documents").objectStore("documents");
  const [keys, values] = await Promise.all([request(store.getAllKeys()), request(store.getAll())]);
  database.close();
  const rows: Record<string, string> = {};
  for (const [index, key] of keys.entries()) {
    const bytes = (values[index] as { archive?: Uint8Array }).archive;
    rows[String(key)] = bytes ? `${bytes.length}:${[...new Uint8Array(await crypto.subtle.digest("SHA-256", bytes as BufferSource))].slice(0, 8).join(".")}` : "-";
  }
  return rows;
});
const changedKeys = (before: Record<string, string> | null, after: Record<string, string> | null) => Object.keys(after ?? {}).filter(key => after![key] !== before?.[key]);

/** ⏳️ Waits until the stored records differ from `before` and then stay the same for three seconds. */
async function settled(page: Page, before: Record<string, string> | null, ms = 60_000) {
  let last = await stored(page), since = Date.now();
  for (const deadline = Date.now() + ms; Date.now() < deadline; await page.waitForTimeout(500)) {
    const next = await stored(page);
    if (JSON.stringify(next) !== JSON.stringify(last)) [last, since] = [next, Date.now()];
    else if (changedKeys(before, last).length > 0 && Date.now() - since >= 3000) break;
  }
  return { records: last, changed: changedKeys(before, last) };
}

/** 📌️ Recognizes stored document archives across browser folder and draft identities. */
const isDocumentArchive = (key: string) => key.startsWith("browser:data/os/autosave/") && key.includes("\u0000")
  || key.endsWith(".archive") && !key.startsWith("blob\u0000") && !key.includes("\u0000os.config.");

/** 🔑️ Identifies two confirmed mutations of the same stored browser document. */
function sharedArchiveWrite(first: Awaited<ReturnType<typeof settled>>, second: Awaited<ReturnType<typeof settled>>) {
  const keys = first.changed.filter(key => isDocumentArchive(key) && second.changed.includes(key)
    && first.records?.[key] !== second.records?.[key]);
  return keys.length === 1 ? keys[0] ?? null : null;
}

async function savedText(pane: Pane, name: string, marker: string, page = "1") {
  const file = await pane.save(name).catch(error => ({ path: "", bytes: new Uint8Array(), error: String(error).slice(0, 200) }));
  return file.bytes.byteLength > 0 ? oracle("text", file.path, page, marker) : { ok: false, output: "error" in file ? file.error : "empty download" };
}

/** ✍️ Inserts `marker` and waits until the change is stored. */
async function edit(pane: Pane, marker: string) {
  await pane.page.waitForTimeout(3000);
  const before = await stored(pane.page);
  await pane.showTab("pdf.object");
  await pane.insertText(marker, "1");
  return settled(pane.page, before);
}

const opened = async (pane: Pane, path: string) => {
  const before = await stored(pane.page);
  const result = await pane.open(path);
  if (!result.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error(`open failed: ${result.notice}`);
  await settled(pane.page, before, 20_000);
  return result;
};

const band = (page: Page) => page.locator("[data-semio-recent-documents]");
const options = (page: Page) => band(page).locator("select option").evaluateAll(nodes => nodes.map(node => (node.textContent ?? "").trim()));

async function withPane(browser: Browser, language: Language, step: string, work: (pane: Pane) => Promise<void>, allowed?: RegExp) {
  const pane = await session(browser, locale(language), `${step}-${language}`);
  try {
    await work(pane);
    await pane.shot(`${language}-${step}`);
    consoleVerdict(`${language} ${step}`, pane, allowed);
  } finally { await pane.context.close(); }
}

const local = (browser: Browser, language: Language) => withPane(browser, language, "local", async pane => {
  const result = await pane.open(a);
  await pane.page.waitForTimeout(3000);
  const read = await savedText(pane, `${language}-local.pdf`, "Library A");
  const records = await stored(pane.page);
  verdict(language, "a local file opens on the static site, saves and is stored in the browser", result.notice.startsWith("shell.documentTransfer.file-opened|") && read.ok && Object.keys(records ?? {}).length > 0, { notice: result.notice, reader: read.output, records });
});

const reloading = (browser: Browser, language: Language) => withPane(browser, language, "reload", async pane => {
  const marker = `Persisted ${language}`;
  const kept = await edit(pane, marker);
  await reload(pane.page);
  const shown = await pane.shows(marker, 60_000);
  const read = await savedText(pane, `${language}-reloaded.pdf`, marker);
  verdict(language, "an edit of a new document is still there after a reload", kept.changed.length > 0 && shown && read.ok, { storedKeys: kept.changed, shown, reader: read.output });
});

const library = (browser: Browser, language: Language) => withPane(browser, language, "library", async pane => {
  const text = labels[language];
  await opened(pane, a);
  await edit(pane, "Kept in A");
  await opened(pane, b);
  await edit(pane, "Kept in B");
  await reload(pane.page);
  const current = await savedText(pane, `${language}-current.pdf`, "Kept in B");
  await band(pane.page).waitFor({ state: "visible", timeout: 30_000 }).catch(() => undefined);
  const listed = await options(pane.page);
  const usage = await pane.page.locator("[data-semio-storage-usage]").textContent().catch(() => null);
  verdict(language, "after a reload the last file is open again and the first is listed", current.ok && listed.some(name => name.includes("persist-a")), { reader: current.output, listed, usage });
  const wanted = listed.find(name => name.includes("persist-a"));
  if (!wanted) return;
  await band(pane.page).locator("select").selectOption({ label: wanted });
  await band(pane.page).getByRole("button", { name: text.open, exact: true }).click();
  await pane.shows("Kept in A", 60_000);
  const reached = await savedText(pane, `${language}-reopened-a.pdf`, "Kept in A");
  verdict(language, "the first file opens from the list with its edit", reached.ok, { reader: reached.output });
  await reload(pane.page);
  await band(pane.page).waitFor({ state: "visible", timeout: 30_000 });
  const lastUsed = await savedText(pane, `${language}-last-used.pdf`, "Kept in A");
  verdict(language, "a reload reopens the document used last, not the one opened last", lastUsed.ok, { reader: lastUsed.output });
  const again = await options(pane.page);
  const doomed = again.find(name => name.includes("persist-b"));
  if (!doomed) { verdict(language, "the second file is listed for deletion", false, { again }); return; }
  await band(pane.page).locator("select").selectOption({ label: doomed });
  const before = await stored(pane.page);
  const confirmation = pane.page.locator("[data-semio-delete-confirmation]");
  await band(pane.page).getByRole("button", { name: text.delete, exact: true }).click();
  await confirmation.waitFor({ state: "visible", timeout: 10_000 });
  const focused = await pane.page.evaluate(() => (document.activeElement?.textContent ?? "").trim());
  await pane.shot(`${language}-delete-confirmation`);
  await confirmation.getByRole("button", { name: text.keep, exact: true }).click();
  await pane.page.waitForTimeout(2000);
  const untouched = JSON.stringify(await stored(pane.page)) === JSON.stringify(before) && (await options(pane.page)).includes(doomed);
  await band(pane.page).getByRole("button", { name: text.delete, exact: true }).click();
  await confirmation.getByRole("button", { name: text.delete, exact: true }).click();
  await pane.page.waitForTimeout(5000);
  const after = await stored(pane.page);
  const removed = Object.keys(before ?? {}).filter(key => !(key in (after ?? {})));
  await reload(pane.page);
  const finally_ = await options(pane.page).catch(() => [] as string[]);
  verdict(language, "a stored document is deleted only after confirmation, with Keep focused, and stays gone", focused === text.keep && untouched && removed.length > 0 && !finally_.some(name => name.includes("persist-b")), { focused, untouched, removed, listedAfterReload: finally_ });
});

const tabs = (browser: Browser, language: Language) => withPane(browser, language, "tabs", async pane => {
  const initial = await edit(pane, "Before tabs");
  const second = await session(browser, locale(language), `tabs-second-${language}`, undefined, { context: pane.context });
  const baselineSeen = await second.shows("Before tabs", 60_000);
  const secondWrite = await edit(second, "From the second tab");
  const sharedArchive = sharedArchiveWrite(initial, secondWrite);
  await pane.page.waitForTimeout(5000);
  await edit(pane, "From the first tab");
  await pane.page.waitForTimeout(5000);
  const banner = await pane.page.locator("[data-semio-tab-conflict]").textContent().catch(() => null);
  await pane.shot(`${language}-tabs-first`);
  const third = await session(browser, locale(language), `tabs-third-${language}`, undefined, { context: pane.context });
  const persistedSeen = await third.shows("From the second tab", 60_000);
  const keptSecond = await savedText(third, `${language}-tabs-stored.pdf`, "From the second tab");
  const keptFirst = await savedText(third, `${language}-tabs-stored-first.pdf`, "From the first tab");
  verdict(language, "with two tabs neither edit is lost silently: both are stored, or the first says it is out of date and the second one's edit is stored", baselineSeen && sharedArchive !== null && persistedSeen && keptSecond.ok && (keptFirst.ok || (banner ?? "").includes(labels[language].conflict)), { baselineSeen, sharedArchive, firstWrite: initial.changed, secondWrite: secondWrite.changed, persistedSeen, banner, keptSecond: keptSecond.output, keptFirst: keptFirst.ok });
});

const title = (browser: Browser, language: Language) => withPane(browser, language, "title", async pane => {
  await edit(pane, "Titled");
  const wanted = language === "en" ? "Uncommitted title" : "Titel ohne Eingabetaste";
  const field = pane.page.getByRole("textbox", { name: labels_[language], exact: true }).first();
  const before = await stored(pane.page);
  await field.fill(wanted);
  await reload(pane.page);
  await settled(pane.page, before, 10_000);
  await pane.showTab("pdf.object");
  let shown = await pane.titleValue(language);
  for (const deadline = Date.now() + 20_000; shown !== wanted && Date.now() < deadline; shown = await pane.titleValue(language)) await pane.page.waitForTimeout(1000);
  const file = await pane.save(`${language}-title.pdf`);
  const read = kitOracle("title", file.path, wanted);
  verdict(language, "a title typed and not confirmed is kept when the page is left at once", shown === wanted && read.ok, { wanted, shown, reader: read.output });
  const later = `${wanted} 2`;
  await pane.page.getByRole("textbox", { name: labels_[language], exact: true }).first().fill(later);
  await pane.page.waitForTimeout(5000);
  await reload(pane.page);
  await pane.showTab("pdf.object");
  let second = await pane.titleValue(language);
  for (const deadline = Date.now() + 20_000; second !== later && Date.now() < deadline; second = await pane.titleValue(language)) await pane.page.waitForTimeout(1000);
  verdict(language, "a title typed and left alone for five seconds is kept after a reload", second === later, { later, second });
});

/** 🔕️ The first tab's store worker never hears of the second one's writes (the listener is muted in the served script), so it is the stale one. */
const stale = (browser: Browser, language: Language) => withPane(browser, language, "stale", async pane => {
  let muted = 0;
  await pane.context.route("**/*.js", async route => {
    const response = await route.fetch(), body = await response.text();
    if (!body.includes("semio.backbone")) return route.fulfill({ response });
    muted++;
    await route.fulfill({ response, body: `Object.defineProperty(BroadcastChannel.prototype, "onmessage", { set() {} });\n${body}` });
  });
  await reload(pane.page);
  const initial = await edit(pane, "Before tabs");
  const second = await session(browser, locale(language), `stale-second-${language}`, undefined, { context: pane.context });
  const baselineSeen = await second.shows("Before tabs", 60_000);
  const secondWrite = await edit(second, "Newer edit");
  const sharedArchive = sharedArchiveWrite(initial, secondWrite);
  const inserted = await pane.insertText("Stale edit", "1").then(() => "", error => String(error).slice(0, 200));
  const conflict = pane.page.locator("[data-semio-tab-conflict]");
  const said = await conflict.waitFor({ state: "visible", timeout: 30_000 }).then(() => true, () => false);
  const banner = said ? await conflict.textContent() : null;
  await pane.shot(`${language}-stale`);
  let loaded = { ok: false, output: "no banner" };
  let staleAbsent = false;
  if (said) {
    await conflict.getByRole("button", { name: labels[language].load, exact: true }).click();
    await pane.page.waitForTimeout(15_000);
    const newerSeen = await pane.shows("Newer edit", 60_000);
    if (newerSeen) {
      const file = await pane.save(`${language}-stale-loaded.pdf`);
      loaded = oracle("text", file.path, "1", "Newer edit");
      staleAbsent = oracle("without", file.path, "Stale edit").ok;
    }
  }
  verdict(language, "the older tab says it is out of date and loads the stored version on request", muted > 0 && baselineSeen && sharedArchive !== null && said && (banner ?? "").includes(labels[language].conflict) && loaded.ok && staleAbsent, { mutedScripts: muted, baselineSeen, sharedArchive, firstWrite: initial.changed, secondWrite: secondWrite.changed, inserted, banner, loaded: loaded.output, staleAbsent, faults: pane.faults.filter(fault => !/DEBUGREFUSE/u.test(fault)).slice(0, 6) });
}, /external-divergence|conflict|diverg|409/u);

const corrupt = (browser: Browser, language: Language) => withPane(browser, language, "corrupt", async pane => {
  const marker = "Doomed archive";
  const kept = await edit(pane, marker);
  const keys = kept.changed.filter(key => !key.startsWith("blob\u0000"));
  await pane.page.evaluate(async keys => {
    const database = await new Promise<IDBDatabase>(resolve => { const request = indexedDB.open("semio.backbone"); request.onsuccess = () => resolve(request.result); });
    const transaction = database.transaction("documents", "readwrite"), store = transaction.objectStore("documents");
    for (const key of keys) { const request = store.get(key); request.onsuccess = () => store.put({ ...request.result, archive: new Uint8Array([1, 2, 3, 4]), mirror: undefined }, key); }
    await new Promise(resolve => { transaction.oncomplete = resolve; });
    database.close();
  }, keys);
  await reload(pane.page);
  const notices = await pane.notices();
  const told = notices.some(line => line.startsWith("browser-documents.reopen-failed|") && line.includes(labels[language].reopenFailed));
  await pane.shot(`${language}-corrupt`);
  const empty = await pane.save(`${language}-corrupt.pdf`).then(file => oracle("without", file.path, marker), error => ({ ok: false, output: String(error).slice(0, 200) }));
  const after = await stored(pane.page);
  const bytesKept = keys.every(key => (after?.[key] ?? "").startsWith("4:"));
  verdict(language, "a corrupt stored archive starts an empty document with a notice and keeps the bytes", keys.length > 0 && told && empty.ok && bytesKept, { keys, notices, empty: empty.output, bytesKept });
}, /browser-folder|autosave|reopen|archive|could not|failed/iu);

const flows: Record<string, (browser: Browser, language: Language) => Promise<void>> = { local, reload: reloading, title, library, stale, tabs, corrupt };
const steps = Object.fromEntries((["en", "de"] as const).flatMap(language => Object.entries(flows).map(([name, flow]) => [`${name}-${language}`, (browser: Browser) => flow(browser, language)])));
/** 💥️ Restores an acknowledged archive after Chromium terminates its isolated renderer. */
async function committedCrash(browser: Browser, language: Language) {
  const marker = language === "en" ? "Stored before renderer crash" : "Vor dem Absturz gespeichert";
  const pane = await session(browser, locale(language), `committed-crash-${language}`);
  try {
    const written = await edit(pane, marker);
    const archive = written.changed.find(isDocumentArchive);
    const fingerprint = archive === undefined ? undefined : written.records?.[archive];
    if (!archive || !fingerprint) throw new Error("No archive identity in the storage receipt: " + JSON.stringify(written.changed));
    const cdp = await pane.context.newCDPSession(pane.page);
    const crashed = pane.page.waitForEvent("crash", { timeout: 12_000 });
    void cdp.send("Page.crash").catch(() => undefined);
    await crashed;
    await pane.page.close({ runBeforeUnload: false }).catch(() => undefined);

    const opened = await session(browser, locale(language), `committed-crash-reopen-${language}`, undefined, { context: pane.context });
    const shown = await opened.shows(marker, 60_000);
    const restored = await stored(opened.page);
    const file = await savedText(opened, `${language}-committed-crash.pdf`, marker);
    verdict(language, "an acknowledged edit reopens after its renderer crashes", shown && restored?.[archive] === fingerprint && file.ok,
      { crashed: true, documentArchive: archive, shown, storedArchiveMatches: restored?.[archive] === fingerprint, reader: file.output });
    consoleVerdict(`${language} post-crash`, opened);
  } finally { await pane.context.close(); }
}

await runSteps(Object.keys(steps), { ...steps, "crash-en": browser => committedCrash(browser, "en"), "crash-de": browser => committedCrash(browser, "de") });

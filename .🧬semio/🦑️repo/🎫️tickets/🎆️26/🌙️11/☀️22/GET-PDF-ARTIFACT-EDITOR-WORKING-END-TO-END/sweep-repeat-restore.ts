import type { Browser, BrowserContext, Page } from "playwright";
import { basename, isAbsolute, join, relative, resolve, sep } from "node:path";
import { python } from "./command-python.ts";
import { observeCoreDelivery } from "./editor-core-observer.ts";
import { readStaticCoreProof } from "./static-core-proof.mjs";
import { out, reload, runSteps, session, uiControl, verdicts } from "./journey-kit.ts";

/** 🔁️ Opt-in two-reload acceptance for the frozen PDF editor; no watchdog, noise or budget overrides. */
const allowed = new Set(["PDF_PANE_URL", "PDF_JOURNEY_OUT", "PDF_ACCEPTANCE_PYTHON", "PDF_STATIC_CORE_PROOF"]);
for (const key of Object.keys(process.env)) if ((key.startsWith("PDF_") && !allowed.has(key)) || key === "INSERT_WAIT_MS" || key === "SEMIO_RUNTIME_DIAGNOSTICS") throw new Error(`The repeat gate does not allow ${key}`);
if (!process.env.PDF_PANE_URL || !process.env.PDF_STATIC_CORE_PROOF || !process.env.PDF_JOURNEY_OUT) throw new Error("The frozen site URL, static core proof and separate output directory are required");
const outputRelative = relative(resolve(import.meta.dir, "🗑️generated"), out);
if (!outputRelative || isAbsolute(outputRelative) || outputRelative === ".." || outputRelative.startsWith(`..${sep}`)) throw new Error("Repeat evidence must use a separate ticket-generated directory");

const proofPath = process.env.PDF_STATIC_CORE_PROOF!;
const proof = readStaticCoreProof(await Bun.file(proofPath).json());

async function observeStaticEditor(context: BrowserContext, page: Page, url: string) {
  const finish = await observeCoreDelivery(context, page, url, proof.hashes, proof.sizes, proof.directory);
  return async () => {
    const delivery = await finish();
    verdicts.push({ step: "Chromium received every staged static editor core", pass: delivery.verified, evidence: { ...delivery, component: proof.component, proofPath } });
    if (!delivery.verified) throw new Error("The browser delivery did not match the captured static editor");
  };
}

type Archive = { key: string; bytes: number; sha256: string };
type ArchiveScope = { exclude: string[]; target?: string; minimumBytes?: number };
async function readArchive(page: Page, scope: ArchiveScope): Promise<Archive | null> {
  return page.evaluate(async ({ exclude, target, minimumBytes = 1 }) => {
    if (!(await indexedDB.databases()).some(entry => entry.name === "semio.backbone")) return null;
    const db = await new Promise<IDBDatabase>((resolve, reject) => {
      const request = indexedDB.open("semio.backbone");
      request.onsuccess = () => resolve(request.result);
      request.onerror = () => reject(request.error);
    });
    try {
      if (!db.objectStoreNames.contains("documents")) return null;
      const store = db.transaction("documents").objectStore("documents");
      const wait = <T>(request: IDBRequest<T>) => new Promise<T>((resolve, reject) => {
        request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error);
      });
      const keys = target === undefined ? (await wait(store.getAllKeys())).filter((key): key is string =>
        typeof key === "string" && key.includes("\0") && !key.startsWith("blob\0") && !key.endsWith("\0os.config.local-catalog") && !exclude.includes(key),
      ) : [target];
      if (keys.length > 32) throw new Error("Too many candidate archives in the isolated repeat profile");
      const archives = db.transaction("documents").objectStore("documents");
      const rows = await Promise.all(keys.map(async key => {
        const record = (await wait(archives.get(key))) as {
          archive?: Uint8Array;
          mirror?: { state: string; aggregate: string; staged?: { aggregate: string; archive: Uint8Array } };
          deletedAtMs?: number;
        } | undefined;
        if (!record || record.deletedAtMs !== undefined) return [];
        const mirror = record.mirror;
        const archive = mirror === undefined || mirror.state === "generic"
          ? record.archive
          : mirror.state === "published" && mirror.staged?.aggregate === mirror.aggregate ? mirror.staged.archive : undefined;
        return archive instanceof Uint8Array && archive.byteLength >= minimumBytes ? [{ key, archive }] : [];
      }));
      const first = rows.flat().sort((a, b) => b.archive.byteLength - a.archive.byteLength)[0];
      if (!first) return null;
      if (first.archive.byteLength > 128 * 1024 * 1024) throw new Error("Archive exceeds the repeat probe bound");
      const hash = new Uint8Array(await crypto.subtle.digest("SHA-256", first.archive));
      return { key: first.key, bytes: first.archive.byteLength, sha256: [...hash].map(byte => byte.toString(16).padStart(2, "0")).join("") };
    } finally { db.close(); }
  }, scope);
}

async function archiveKeys(page: Page): Promise<string[]> {
  return page.evaluate(async () => {
    if (!(await indexedDB.databases()).some(entry => entry.name === "semio.backbone")) return [];
    const database = await new Promise<IDBDatabase>((resolve, reject) => {
      const request = indexedDB.open("semio.backbone");
      request.onsuccess = () => resolve(request.result);
      request.onerror = () => reject(request.error);
    });
    try {
      if (!database.objectStoreNames.contains("documents")) return [];
      const request = database.transaction("documents").objectStore("documents").getAllKeys();
      const keys = await new Promise<IDBValidKey[]>((resolve, reject) => {
        request.onsuccess = () => resolve(request.result);
        request.onerror = () => reject(request.error);
      });
      return keys.filter((key): key is string => typeof key === "string");
    } finally { database.close(); }
  });
}

async function settleArchive(page: Page, scope: ArchiveScope, previous?: Archive): Promise<Archive> {
  const end = performance.now() + 120_000;
  let last: Archive | null = null, stableFrom = 0;
  while (performance.now() < end) {
    const current = await readArchive(page, scope);
    const changed = current && (!previous || current.sha256 !== previous.sha256);
    if (!changed) { last = null; stableFrom = 0; }
    else if (!last || current.key !== last.key || current.sha256 !== last.sha256) { last = current; stableFrom = performance.now(); }
    else if (performance.now() - stableFrom >= 8000) return current;
    await page.waitForTimeout(1000);
  }
  throw new Error("Archive did not change and stay stable within 120 s");
}

async function bounded<T>(label: string, milliseconds: number, run: () => Promise<T>): Promise<{ value: T; ms: number }> {
  const started = performance.now();
  let timer: ReturnType<typeof setTimeout> | undefined;
  try {
    const value = await Promise.race([run(), new Promise<never>((_, reject) => { timer = setTimeout(() => reject(new Error(`${label} exceeded ${milliseconds} ms`)), milliseconds); })]);
    return { value, ms: Math.round(performance.now() - started) };
  } finally { if (timer !== undefined) clearTimeout(timer); }
}

async function repeated(browser: Browser, name: string) {
  const file = join(out, "fixtures", `reload-${name}.pdf`);
  if (!await Bun.file(file).exists()) throw new Error(`Fixture is missing: ${file}`);
  const pane = await session(browser, "en-US", `repeat-${name}`, undefined, { observeCores: observeStaticEditor, consoleLimitBytes: 1_000_000 });
  const expectedFilename = basename(file);
  const result: Record<string, unknown> = { sourceBytes: Bun.file(file).size, expectedFilename };
  const phases: { phase: string; elapsedMs: number }[] = [];
  const memory: { phase: string; elapsedMs: number; bytes: number; budget: number }[] = [];
  const began = performance.now();
  let phase = "open", checksComplete = false, memoryDropped = 0, refusals = 0;
  const enter = (next: string) => { phase = next; phases.push({ phase, elapsedMs: Math.round(performance.now() - began) }); };
  pane.page.on("console", entry => {
    const text = entry.text();
    if (/plugin\.document-load\.(?:incomplete|fault|failed|cancelled)|archive parent pair must hold/u.test(text)) refusals++;
    const match = /guest linear memory at (\d+) B.*of the (\d+) B budget/u.exec(text.split("\n", 1)[0]!);
    if (match) {
      if (memory.length < 16) memory.push({ phase, elapsedMs: Math.round(performance.now() - began), bytes: Number(match[1]), budget: Number(match[2]) });
      else memoryDropped++;
    }
  });
  const run = async <T>(label: string, ms: number, action: () => Promise<T>) => {
    enter(label);
    const done = await bounded(label, ms, action);
    result[`${label}Ms`] = done.ms;
    return done.value;
  };
  const waitMarkers = async (markers: string[]) => {
    const deadline = performance.now() + 180_000;
    while (performance.now() < deadline) {
      if (await pane.page.locator("[data-semio-reopen-skipped]").count()) throw new Error("Document reopen was skipped");
      let found = true;
      for (const marker of markers) if (!await pane.shows(marker, 1000)) { found = false; break; }
      if (found) return;
      await pane.page.waitForTimeout(500);
    }
    throw new Error(`Reopened document did not show ${markers.join(", ")}`);
  };
  try {
    const exclude = await archiveKeys(pane.page);
    const opened = await run("open", 300_000, () => pane.open(file, 300_000));
    if (!opened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error(opened.notice);
    await pane.verifyOfficialEditor!();
    await pane.page.waitForTimeout(4000);
    await (await uiControl(pane.page, "pdf-view-fit-page")).click();
    await pane.showTab("pdf.object");
    const minimumBytes = Math.floor(Bun.file(file).size * 0.75);
    const initial = await run("initialArchive", 130_000, () => settleArchive(pane.page, { exclude, minimumBytes }));
    const archiveScope = { exclude: [], target: initial.key };
    const one = await run("editOne", 90_000, () => pane.insertText("Edit one", "1"));
    if (!one.visible) throw new Error("First edit was not visible");
    const firstArchive = await run("firstArchive", 130_000, () => settleArchive(pane.page, archiveScope, initial));
    result.firstArchive = firstArchive;
    await run("firstReload", 300_000, async () => { await reload(pane.page); await waitMarkers(["Edit one"]); });
    await pane.showTab("pdf.object");
    const beforeTwo = await readArchive(pane.page, archiveScope);
    if (!beforeTwo) throw new Error("Archive was absent after the first reload");
    const two = await run("editTwo", 90_000, () => pane.insertText("Edit two", "1"));
    if (!two.visible) throw new Error("Second edit was not visible");
    const firstSave = await run("firstSave", 100_000, () => pane.save(`repeat-${name}-first.pdf`).then(({ path, suggested }) => ({ path, suggested })));
    result.firstSuggestedFilename = firstSave.suggested;
    const secondArchive = await run("secondArchive", 130_000, () => settleArchive(pane.page, archiveScope, beforeTwo));
    result.secondArchive = secondArchive;
    await run("secondReload", 300_000, async () => { await reload(pane.page); await waitMarkers(["Edit one", "Edit two"]); });
    await pane.shot(`repeat-${name}`);
    const secondSave = await run("secondSave", 100_000, () => pane.save(`repeat-${name}-second.pdf`).then(({ path, suggested }) => ({ path, suggested })));
    result.secondSuggestedFilename = secondSave.suggested;
    enter("independentReaders");
    const oracle = Bun.spawnSync([...python, join(import.meta.dir, "repeat-restore-oracle.py"), file, firstSave.path, secondSave.path, "Edit one", "Edit two"], { stdout: "pipe", stderr: "pipe", timeout: 120_000 });
    result.readers = oracle.exitCode === 0 ? JSON.parse(oracle.stdout.toString()) : { error: oracle.stderr.toString().slice(-2000), exitCode: oracle.exitCode };
    if (oracle.exitCode !== 0) throw new Error("Independent PDF reader checks failed");
    if (firstSave.suggested !== expectedFilename || secondSave.suggested !== expectedFilename) {
      throw new Error("A Save after reload did not preserve the opened PDF filename");
    }
    checksComplete = true;
  } catch (error) {
    result.error = String(error).slice(0, 1000);
  } finally {
    result.phases = phases;
    result.linearMemory = memory;
    result.memorySamplesDropped = memoryDropped;
    result.refusals = refusals;
    result.notices = (await pane.notices().catch(() => [] as string[])).slice(-12);
    await pane.context.close();
    const logStats = pane.consoleStats();
    result.console = logStats;
    result.faults = pane.faults.slice(0, 64);
    const pass = checksComplete && refusals === 0 && pane.faults.length === 0 && logStats.dropped === 0 && logStats.faultsDropped === 0 && memoryDropped === 0;
    verdicts.push({ step: `repeat ${name}: two edits survive two reloads and both Saves preserve images`, pass, evidence: result });
    console.log(`TIMING repeat-${name} ${JSON.stringify(result)}`);
  }
}

const names = ["1200k", "3m", "8m"];
const supplied = process.argv.slice(2);
if (supplied.length > 1 || supplied.some(name => !names.includes(name))) throw new Error("Provide one repeat fixture size: 1200k, 3m or 8m");
const fixtureBuild = Bun.spawnSync([...python, join(import.meta.dir, "reload-large-fixtures.py"), join(out, "fixtures")], { stdout: "pipe", stderr: "pipe", timeout: 120_000 });
if (fixtureBuild.exitCode !== 0) throw new Error("Could not generate repeat fixtures: " + fixtureBuild.stderr.toString().slice(-2000));
await runSteps(["1200k"], Object.fromEntries(names.map(name => [name, (browser: Browser) => repeated(browser, name)])));

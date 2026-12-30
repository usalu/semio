import "./setup.ts";
import { readable } from "./report.ts";
import { existsSync, readFileSync, readdirSync, statSync, writeFileSync } from "node:fs";
import { assert, attachFolder, awaitBeacon, commandKit, dismissIntroduction, isCommand, type CommandId, join, out, root, runJourneys, session, url, verdicts, type Browser } from "../../../../🌙️09/☀️01/SOURCING-END-TO-END/journey-kit.ts";
import { byId, reuseStock, stock } from "./demo-stock.ts";
import { forgetVisitor } from "./fresh-visitor.ts";
import { column } from "./table.ts";

/** ⏪️ Sourcing curation editor journey (6081) for HISTORY and IMPORT/EXPORT: checkpoint, checkout, alternatives, revert to command, the history edit chain with its finish dialog, command filter, undo/redo, archive export and import, folder sync with a second browser context; English and German.
 * Every step starts from a freshly reloaded editor so one refused feature cannot hide the next.
 * Usage: `JOURNEY=history [STEPS=<regex of step names>] bun journey-history.ts [en|de ...]` with the native sourcing host answering on 6081.
 * Writes screenshots, downloads and `history.json` under `🗑️generated/journey`.
 * @see ./journey-kit.ts
 * @see ./🕰️history-io-features.md */

const labels = {
  en: { backwards: "Backwards", checkout: "Checkout Checkpoint", edit: "Edit", withdraw: "Withdraw", attach: "Attach", detach: "Detach", panelNoise: /Panel|Example/u, current: /Current/u },
  de: { backwards: "Zurück bis hier", checkout: "Checkpoint auschecken", edit: "Bearbeiten", withdraw: "Zurückziehen", attach: "Verbinden", detach: "Trennen", panelNoise: /Panel|Beispiel|Fenster/u, current: /Aktuell/u },
} as const;

const historyPrefix = "panel:framework.panel.history/";
const checkpoints = (shown: string[]) => shown.filter(row => /Checkpoint/u.test(row)).length;
const folderFile = (folder: string) => join(folder, ".semio", "events.semio");

async function journey(browser: Browser, language: "en" | "de") {
  const s = await session(browser, language);
await s.context.addInitScript(() => {
  const log: unknown[] = [];
  (window as unknown as { __turns: unknown[] }).__turns = log;
  const brief = (value: unknown, depth = 0): unknown => {
    if (value instanceof Uint8Array || value instanceof ArrayBuffer) {
      const bytes = value instanceof ArrayBuffer ? new Uint8Array(value) : value;
      return `bytes ${bytes.byteLength} ${new TextDecoder().decode(bytes.subarray(0, 6000)).replace(/[^\x20-\x7e]+/g, " ")}`;
    }
    if (typeof value === "string") return value.length > 6000 ? `${value.slice(0, 6000)}… (${value.length})` : value;
    if (typeof value === "bigint") return `${value}`;
    if (value === null || typeof value !== "object") return value;
    if (depth > 9) return "…";
    if (Array.isArray(value)) return value.length > 48 ? [...value.slice(0, 48).map(entry => brief(entry, depth + 1)), `… ${value.length} entries`] : value.map(entry => brief(entry, depth + 1));
    return Object.fromEntries(Object.entries(value).map(([key, entry]) => [key, brief(entry, depth + 1)]));
  };
  const Real = window.Worker;
  window.Worker = class extends Real {
    constructor(script: string | URL, options?: WorkerOptions) {
      super(script, options);
      if (!String(script).includes("shard-worker")) return;
      const post = this.postMessage.bind(this);
      this.postMessage = ((message: any, transfer?: any) => {
        if (message?.requestId) log.push({ t: performance.now(), dir: "ask", stack: (Error.stackTraceLimit = 40, new Error().stack?.split("\n").slice(1).map((line) => line.trim().replace(/https?:\/\/[^\/]+\//, "")).join(" < ")), id: message.requestId, kind: message.kind, events: brief(message.events), page: message.commandPage ? brief(message.commandPage) : undefined, frame: brief(message.frame), text: message.events?.[0]?.kind === "message" ? new TextDecoder().decode(new Uint8Array(message.events[0].payload.payload)) : undefined, job: message.jobKind, request: brief(message.request) });
        post(message, transfer);
      }) as typeof this.postMessage;
      this.addEventListener("message", event => {
        const data = (event as MessageEvent).data;
        if (data?.kind !== "result" && data?.kind !== "error") return;
        const results = Array.isArray(data.value) ? data.value : [data.value];
        const size = (value: unknown) => { try { return JSON.stringify(value, (_, entry) => (typeof entry === "bigint" ? `${entry}` : entry instanceof Uint8Array ? "b".repeat(entry.byteLength) : entry)).length; } catch { return -1; } };
        log.push({ t: performance.now(), dir: "answer", ingress: brief(results.map((result: any) => result?.commandIngress).filter(Boolean)), id: data.requestId, kind: data.kind, timings: data.timings, patches: results.flatMap(result => result?.uiPatches ?? []).map((patch: any) => ({ surface: patch?.surface?.surface, size: size(patch), head: brief(patch) })), effects: results.flatMap(result => result?.effects ?? []).map((effect: any) => ({ tag: effect?.tag, val: { payload: brief(effect?.val?.payload?.payload ?? effect?.val?.payload) } })), keys: results[0] && typeof results[0] === "object" ? Object.keys(results[0]) : undefined, error: data.kind === "error" ? brief(data.error ?? data.message) : undefined });
      });
    }
  };
});
  await s.context.addInitScript(() => { try { localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"); } catch { /* opaque origin */ } });
  const spoken: string[] = [];
  s.page.on("console", message => { spoken.push(`${Math.round(performance.now())} ${message.text().slice(0, 3000)}`); if (spoken.length > 80000) spoken.pop(); });
  const dump = async (label: string) => {
    const turns = await s.page.evaluate(() => (window as unknown as { __turns: unknown[] }).__turns.slice(-6000)).catch(() => []);
    writeFileSync(join(out, `${label}-${language}-${Date.now()}.json`), JSON.stringify({ spoken: spoken.slice(0, 12000), turns }));
  };
  const { page, t, pool, curated, rowIn, settle, eventually } = s;
  const baseStep = readable(s.step, language);
  const l = labels[language];
  const ipe = byId("steel-profiles-ipe-200")[language];
  const kvh = byId("wood-slabs-clt-160-5s")[language];
  const historyOpen = () => page.locator(`[id='${historyPrefix}framework.history.actions']`).isVisible().catch(() => false);
  const openHistory = async () => { if (!(await historyOpen())) await page.locator("[id='framework.panel.history']").click(); await eventually(async () => assert.ok(await historyOpen(), "History panel not open")); };
  const rows = () => page.evaluate(prefix => [...document.querySelectorAll(`[id^='${prefix}'][role=treeitem]`)].map(element => (element as HTMLElement).innerText.replace(/\s+/gu, " ").trim()), historyPrefix);
  const rowIds = () => page.evaluate(prefix => [...document.querySelectorAll(`[id^='${prefix}'][role=treeitem]`)].map(element => element.id.slice(prefix.length)), historyPrefix);
  const countCell = (kind: string) => rowIn(curated(), kind).getByRole("spinbutton").first();
  const curatedNames = () => column(curated(), t.name);
  const folders = async (run: () => Promise<Record<string, unknown>>) => (await page.locator("#s-sync-status").count()) === 0 ? { notOffered: "this host has no folder backend; the persistence journey proves what a reload keeps" } : run();
  const add = async (kind: string) => {
    const before = (await curatedNames()).includes(kind) ? Number(await countCell(kind).inputValue()) : 0;
    await rowIn(pool(), kind).getByRole("button", { name: new RegExp(`^${t.increase}, `, "u") }).click();
    await eventually(async () => { assert.ok((await curatedNames()).includes(kind), `${kind} not curated`); assert.equal(Number(await countCell(kind).inputValue()), before + 1, `${kind} count not applied`); });
  };
  const sameSet = (left: string[], right: string[]) => assert.deepEqual([...left].sort(), [...right].sort());
  const entry = (hint: RegExp) => page.locator(`[id^='${historyPrefix}framework.history.commands␟'],[id^='${historyPrefix}framework.history.entry.']`).filter({ hasText: hint }).first();
  const commands = commandKit(page, settle, eventually);
  const historyRow = (key: string) => page.locator(`[id='${historyPrefix}framework.history.${key}']`);
  const menu = async (actionId: CommandId | "undo" | "redo") => {
    if (isCommand(actionId)) return commands.open(actionId);
    await openHistory();
    await eventually(async () => assert.ok(await historyRow(actionId).isVisible(), `History panel row ${actionId} not visible`));
    await historyRow(actionId).click();
    await settle(900);
  };
  const historyAction = (key: string) => historyRow(key);
  const alternatives = () => page.evaluate(prefix => [...document.querySelectorAll(`[id^='${prefix}framework.history.alternative.']`)].map(element => ({ id: element.id.slice(`${prefix}framework.history.alternative.`.length), text: (element as HTMLElement).innerText.replace(/\s+/gu, " ").trim() })), historyPrefix);
  const load = async () => {
    await forgetVisitor(page, new URL(url).origin);
    await page.goto(url);
    assert.match((await awaitBeacon(page, Date.now() + 300_000)) ?? "", /^ready/u);
    await dismissIntroduction(page);
    await settle(3000);
    await openHistory();
  };
  const filterRoundTrip = async (shellNoise = true) => {
    const combo = page.locator(`[id='${historyPrefix}framework.history.filter/framework.history.filter.control']`);
    const choose = async (index: number) => { await combo.click(); await page.getByRole("option").nth(index).click(); await settle(900); };
    const mutations = (shown: string[]) => shown.some(row => row.includes(kvh)), others = (shown: string[]) => shown.some(row => l.panelNoise.test(row));
    await combo.click();
    const offered = await page.getByRole("option").allInnerTexts();
    await page.keyboard.press("Escape");
    assert.equal(offered.length, 3, `filter options ${offered}`);
    await choose(1);
    await eventually(async () => { const shown = await rows(); assert.ok(!mutations(shown) && (!shellNoise || others(shown)), `without mutations ${shown}`); });
    const without = await rows();
    await choose(2);
    await eventually(async () => { const shown = await rows(); assert.ok(mutations(shown) && !others(shown), `only mutations ${shown}`); });
    const only = await rows();
    await choose(0);
    await eventually(async () => { const shown = await rows(); assert.ok(mutations(shown) && (!shellNoise || others(shown)), `all ${shown}`); });
    return { offered, without, only };
  };
  const wanted = (name: string) => process.env.STEPS === undefined || new RegExp(process.env.STEPS, "iu").test(name);
  const step = async (name: string, seed: string[], run: () => Promise<Record<string, unknown>>) => {
    if (!wanted(name)) return;
    await baseStep(name, async () => {
      await load();
      for (const kind of seed) await add(kind);
      return run();
    });
    const last = verdicts.at(-1)!;
    console.log(`${last.pass ? "PASS" : "FAIL"} ${last.step}${last.pass ? "" : ` ${JSON.stringify(last.evidence).slice(0, 300)}`}`);
  };
  const mutationRow = (hint: string) => page.locator(`[id^='${historyPrefix}framework.history.mutation.']`).filter({ hasText: hint }).first();
  const beginEdit = async (hint: string) => {
    const row = mutationRow(hint), item = entry(new RegExp(hint, "u"));
    await eventually(async () => {
      if (await row.isVisible().catch(() => false)) return;
      if ((await item.getAttribute("aria-expanded").catch(() => null)) !== "true") await item.locator("button").first().click();
      await row.waitFor({ state: "visible", timeout: 4000 }).catch(() => undefined);
      assert.ok(await row.isVisible(), `mutation row not shown: entry ${await item.count()} expanded ${await item.getAttribute("aria-expanded").catch(() => "none")} mutations ${JSON.stringify((await rowIds()).filter(id => id.includes("mutation")))}`);
    }, 30_000);
    await row.getByRole("button", { name: l.edit, exact: true }).click();
    await eventually(async () => assert.equal(await page.evaluate(() => (document.activeElement as HTMLElement | null)?.closest("[id*='/framework.history.editor.input.']") !== null), true, "the product did not reveal the editor and move focus to its first input"), 30_000);
  };

  try {
    await step("history panel lists the actions and the recorded commands", [kvh, ipe], async () => {
      const ids = await rowIds();
      for (const key of ["undo", "redo", "commitCheckpoint", "createAlternative", "filter"]) assert.ok(ids.includes(`framework.history.${key}`), `missing ${key}`);
      await eventually(async () => assert.ok((await rows()).filter(row => row.includes(kvh) || row.includes(ipe)).length >= 2, `no curation entries in ${await rows()}`));
      return { rows: await rows() };
    });
    await step("undo and redo via the History panel", [kvh, ipe], async () => {
      await menu("undo");
      await eventually(async () => assert.deepEqual(await curatedNames(), [kvh], "undo did not take the last row back"));
      await menu("redo");
      await eventually(async () => sameSet(await curatedNames(), [kvh, ipe]));
      return { curated: await curatedNames() };
    });
    await step("revert to command takes back only the newer commands", [kvh, ipe], async () => {
      await entry(new RegExp(kvh, "u")).click({ button: "right" });
      await page.getByRole("menuitem", { name: new RegExp(l.backwards, "u") }).first().click();
      await eventually(async () => assert.deepEqual(await curatedNames(), [kvh], "revert kept the newer command"), 15_000);
      await menu("redo");
      await eventually(async () => sameSet(await curatedNames(), [kvh, ipe]));
      return { rows: await rows() };
    });
    await step("history command filter shows only mutations or only other commands", [kvh, ipe], async () => filterRoundTrip());
    await step("commit checkpoint keeps the curated state and records a checkpoint", [kvh], async () => {
      const before = checkpoints(await rows());
      await historyAction("commitCheckpoint").click();
      await eventually(async () => assert.equal(checkpoints(await rows()), before + 1, `no checkpoint row in ${await rows()}`));
      assert.deepEqual(await curatedNames(), [kvh]);
      return { rows: await rows() };
    });
    await step("checkout checkpoint returns the committed state", [kvh], async () => {
      const before = checkpoints(await rows());
      await historyAction("commitCheckpoint").click();
      await eventually(async () => assert.equal(checkpoints(await rows()), before + 1, "checkpoint not recorded"));
      await add(ipe);
      await historyRow("checkoutCheckpoint").focus();
      assert.ok((await historyRow("checkoutCheckpoint").innerText()).replace(/\s+/gu, " ").trim().startsWith(l.checkout), "Checkout Checkpoint accessible name");
      await page.keyboard.press("Enter");
      await settle(900);
      await eventually(async () => assert.deepEqual(await curatedNames(), [kvh], "checkout did not return the checkpoint state"), 15_000);
      return { curated: await curatedNames(), rows: await rows() };
    });
    await step("create alternative branches from the checkpoint and switch alternative moves between the lines", [kvh], async () => {
      const marks = checkpoints(await rows());
      await historyAction("commitCheckpoint").click();
      await eventually(async () => assert.equal(checkpoints(await rows()), marks + 1, "checkpoint not recorded"));
      await add(ipe);
      assert.equal((await alternatives()).length, 0, `the alternatives list stays hidden while only the main line exists ${JSON.stringify(await alternatives())}`);
      await historyAction("createAlternative").click();
      await eventually(async () => assert.equal((await alternatives()).length, 2, `main line and the new alternative ${JSON.stringify(await alternatives())}`));
      await eventually(async () => assert.deepEqual(await curatedNames(), [kvh], "the alternative kept the post-checkpoint edit"));
      const lines = await alternatives();
      const alternative = lines.find(row => l.current.test(row.text))!, main = lines.find(row => row.id !== alternative.id)!;
      const switchTo = (id: string) => page.locator(`[id='${historyPrefix}framework.history.alternative.${id}'] button`).first().click();
      await switchTo(main.id);
      await eventually(async () => sameSet(await curatedNames(), [kvh, ipe]), 15_000);
      await switchTo(alternative.id);
      await eventually(async () => assert.deepEqual(await curatedNames(), [kvh]), 15_000);
      const row = page.locator(`[id='${historyPrefix}framework.history.alternative.${main.id}']`);
      await eventually(async () => assert.ok(await row.getByRole("button").first().isVisible(), "the History panel does not yet offer to switch back to the main line"), 15_000);
      await row.focus();
      await page.keyboard.press("Enter");
      await eventually(async () => sameSet(await curatedNames(), [kvh, ipe]), 15_000);
      return { alternatives: lines };
    });
    const exportArchive = async () => {
      const download = page.waitForEvent("download", { timeout: 20_000 });
      await menu("exportArtifactDocument");
      const file = await download;
      const path = join(out, `history-${language}-${file.suggestedFilename()}`);
      await file.saveAs(path);
      return { name: file.suggestedFilename(), path, bytes: readFileSync(path) };
    };
    const importArchive = async (path: string) => {
      const chooser = page.waitForEvent("filechooser", { timeout: 20_000 });
      await menu("importArtifactDocument");
      await (await chooser).setFiles(path);
    };
    const asViewer = async () => {
      await page.locator("[id='playground.navbar.roles.viewer']").click();
      await settle(5000);
      assert.deepEqual(s.faults.filter(line => /role switch/u.test(line)).map(line => line.slice(0, 300)), [], "the role switch to the viewer failed");
      await openHistory();
    };
    await step("viewer role opens the same document and its history panel lists the commands and filters them", [kvh, ipe], async () => {
      await asViewer();
      await eventually(async () => assert.ok((await rows()).some(row => row.includes(kvh)) && (await rows()).some(row => row.includes(ipe)), `no curation entries in ${await rows()}`));
      const listed = await rows();
      const filtered = await filterRoundTrip(false);
      return { rows: listed, filtered };
    });
    await step("viewer exports the same archive that carries the curated rows", [kvh, ipe], async () => {
      await asViewer();
      const download = page.waitForEvent("download", { timeout: 20_000 });
      await menu("exportArtifactDocument");
      const file = await download;
      const path = join(out, `history-${language}-viewer-${file.suggestedFilename()}`);
      await file.saveAs(path);
      const bytes = readFileSync(path);
      assert.match(file.suggestedFilename(), /^curation-\d{8}T\d{6}Z\.semio-archive$/u);
      assert.equal(bytes.subarray(4, 8).toString("latin1"), "\x89SEM", "archive magic");
      for (const id of ["wood-slabs-clt-160-5s", "steel-profiles-ipe-200"]) assert.ok(bytes.includes(id), `archive lacks ${id}`);
      await eventually(async () => assert.match(await s.body(), language === "en" ? /Exported/u : /exportiert/u));
      return { name: file.suggestedFilename(), size: bytes.length };
    });
    await step("export document downloads a semio archive that carries the curated rows", [kvh, ipe], async () => {
      const { name, bytes } = await exportArchive();
      assert.match(name, /^curation-\d{8}T\d{6}Z\.semio-archive$/u);
      assert.equal(bytes.subarray(4, 8).toString("latin1"), "\x89SEM", "archive magic");
      for (const id of ["wood-slabs-clt-160-5s", "steel-profiles-ipe-200"]) assert.ok(bytes.includes(id), `archive lacks ${id}`);
      await eventually(async () => assert.match(await s.body(), language === "en" ? /Exported/u : /exportiert/u));
      return { name, size: bytes.length };
    });
    await step("import document restores the curated rows into the Empty example", [kvh, ipe], async () => {
      const { path } = await exportArchive();
      await load();
      const selector = page.locator('[id="playground.navbar.fixture"]');
      await selector.click();
      await page.getByRole("option", { name: /^(no example|kein)/iu }).first().click();
      await settle(2500);
      assert.deepEqual(await curatedNames(), [], "the Empty example still holds rows");
      await importArchive(path);
      await eventually(async () => assert.match(await s.body(), language === "en" ? /Opened .* as a new document/u : /als neues Dokument geöffnet/u), 60_000);
      await eventually(async () => sameSet(await curatedNames(), [kvh, ipe]), 20_000);
      return { curated: await curatedNames() };
    });
    await step("a garbage file is refused as not a document archive and changes nothing", [kvh], async () => {
      const garbage = join(out, `history-${language}-garbage.semio-archive`);
      writeFileSync(garbage, "not an archive");
      await importArchive(garbage);
      await eventually(async () => assert.match(await s.body(), language === "en" ? /is not a document archive/u : /ist kein Dokumentarchiv/u), 20_000);
      assert.deepEqual(await curatedNames(), [kvh]);
      return {};
    });
    await step("Save File writes the JSON rfc8259 natural file that an independent parser reads back to the curated rows", [kvh, ipe], async () => {
      const download = page.waitForEvent("download", { timeout: 20_000 });
      await menu("saveArtifactFile");
      const file = await download;
      const path = join(out, `history-${language}-${file.suggestedFilename()}`);
      await file.saveAs(path);
      assert.match(file.suggestedFilename(), /\.json$/u);
      const parsed = JSON.parse(readFileSync(path, "utf8"));
      const rows = (parsed.curated as { objectId: string; count: number }[]).map(row => `${row.objectId}:${row.count}`).sort();
      assert.deepEqual(rows, ["steel-profiles-ipe-200:1", "wood-slabs-clt-160-5s:1"]);
      return { name: file.suggestedFilename(), rows };
    });
    await step("Open File re-imports the JSON natural file into the Empty example", [kvh, ipe], async () => {
      const download = page.waitForEvent("download", { timeout: 20_000 });
      await menu("saveArtifactFile");
      const file = await download;
      const path = join(out, `history-${language}-reopen-${file.suggestedFilename()}`);
      await file.saveAs(path);
      await load();
      await page.locator('[id="playground.navbar.fixture"]').click();
      await page.getByRole("option", { name: /^(no example|kein)/iu }).first().click();
      await settle(2500);
      assert.deepEqual(await curatedNames(), [], "the Empty example still holds rows");
      const chooser = page.waitForEvent("filechooser", { timeout: 20_000 });
      await menu("openArtifactFile");
      await (await chooser).setFiles(path);
      await eventually(async () => sameSet(await curatedNames(), [kvh, ipe]), 60_000);
      return { curated: await curatedNames() };
    });
    await step("text utf-8 and ZIP 2.0 ioEntries stay agent-only: the editor offers the archive pair and the JSON natural file", [], async () => {
      const manifest = await page.evaluate(async () => (await fetch("/%F0%9F%94%8C%EF%B8%8Fplugin-modules/%F0%9F%AA%B5%EF%B8%8Fsourcing/%F0%9F%94%A3%EF%B8%8F.json")).json());
      const entries = manifest.contributions.ioEntries.map((entry: { direction: string; counterpart: { artifactKind: string; standard: string } }) => `${entry.direction} ${entry.counterpart.artifactKind}@${entry.counterpart.standard}`).sort();
      assert.deepEqual(entries, ["export framework.io.text@utf-8", "export s.stdio.json@rfc8259", "export s.stdio.zip@2.0", "import framework.io.text@utf-8", "import s.stdio.json@rfc8259", "import s.stdio.zip@2.0"]);
      const offered = await commands.list("transfer");
      for (const id of ["exportArtifactDocument", "importArtifactDocument", "saveArtifactFile", "openArtifactFile"]) assert.ok(offered.includes(id), `the Transfer commands lack ${id}: ${offered}`);
      assert.deepEqual(offered.filter(id => /zip|txt|text|loadDocumentJson|catalog:out/iu.test(id)), []);
      assert.equal(await page.locator("[id*='catalog:out']").count(), 0);
      return { declared: entries, offered };
    });
    await step("folder sync survives a short offline spell without freezing the editor", [], () => folders(async () => {
      const folder = join(root, ".cache/b/p/m/sourcing-data", `history-${language}-offline-${Date.now()}`);
      await attachFolder(s, folder);
      await add(kvh);
      await eventually(async () => assert.ok(existsSync(folderFile(folder)), "no archive saved"), 20_000);
      await s.context.setOffline(true);
      const before = statSync(folderFile(folder)).size;
      await add(ipe);
      await settle(3000);
      sameSet(await curatedNames(), [kvh, ipe]);
      await s.context.setOffline(false);
      await eventually(async () => assert.ok(statSync(folderFile(folder)).size > before, "the offline edit never reached the folder"), 30_000);
      return { folder, grew: statSync(folderFile(folder)).size - before };
    }));
    await step("detach is offered once a folder is attached", [], () => folders(async () => {
      const folder = join(root, ".cache/b/p/m/sourcing-data", `history-${language}-detach-${Date.now()}`);
      await attachFolder(s, folder);
      await page.locator("[id='framework.sync.folder']").click();
      await eventually(async () => assert.ok(await page.getByRole("button", { name: l.detach, exact: true }).isVisible(), "no detach control for the attached folder"));
      return {};
    }));
    await step("detach stops saving to the folder and attaching the same folder again resumes it", [], () => folders(async () => {
      const folder = join(root, ".cache/b/p/m/sourcing-data", `history-${language}-resume-${Date.now()}`);
      await attachFolder(s, folder);
      await add(kvh);
      await eventually(async () => assert.ok(existsSync(folderFile(folder)), "no archive saved"), 20_000);
      await page.locator("[id='framework.sync.folder']").click();
      await page.getByRole("button", { name: l.detach, exact: true }).click();
      await settle(6000);
      const size = statSync(folderFile(folder)).size;
      await add(ipe);
      await settle(4000);
      assert.equal(statSync(folderFile(folder)).size, size, "a detached folder kept receiving events");
      await attachFolder(s, folder);
      await settle(4000);
      const afterAttach = statSync(folderFile(folder)).size;
      await add(byId("wood-slabs-ribbed-227")[language]);
      await eventually(async () => assert.ok(statSync(folderFile(folder)).size > afterAttach, "the re-attached folder did not resume saving"), 30_000);
      return { folder, caughtUpOnAttach: afterAttach - size, resumed: statSync(folderFile(folder)).size - afterAttach };
    }));
    await step("a second browser context attached to the same folder keeps its own document and appends to the shared archive", [], () => folders(async () => {
      const folder = join(root, ".cache/b/p/m/sourcing-data", `history-${language}-shared-${Date.now()}`);
      await attachFolder(s, folder);
      await add(kvh);
      await eventually(async () => assert.ok(existsSync(folderFile(folder)), "no archive saved"), 20_000);
      await settle(3000);
      const peer = await session(browser, language);
      try {
        await peer.page.goto(url);
        assert.match((await awaitBeacon(peer.page, Date.now() + 300_000)) ?? "", /^ready/u);
        await dismissIntroduction(peer.page);
        await peer.settle(3000);
        await attachFolder(peer, folder);
        const before = statSync(folderFile(folder)).size;
        assert.ok(!(await column(peer.curated(), peer.t.name)).includes(kvh), "a folder is persisted local-only: the second context must keep its own document");
        await peer.rowIn(peer.pool(), ipe).getByRole("button", { name: new RegExp(`^${peer.t.increase}, `, "u") }).click();
        await peer.eventually(async () => assert.ok((await column(peer.curated(), peer.t.name)).includes(ipe), "the second context's own edit is lost"), 20_000);
        await peer.eventually(async () => assert.ok(statSync(folderFile(folder)).size > before, "the second context's edit never reached the shared archive"), 30_000);
        sameSet(await curatedNames(), [kvh]);
      } finally {
        await peer.context.close();
      }
      return { folder, files: readdirSync(join(folder, ".semio")) };
    }));
    let blocked: string | null = null;
    const control = (id: string) => page.locator(`[id='${id}']`);
    const editorInputs = () => page.locator(`[id*='/framework.history.editor.input.']:not([id$='.row']) input, input[id*='/framework.history.editor.input.']`);
    const chain = async (name: string, run: () => Promise<Record<string, unknown>>, seed: string[] = [kvh]) => {
      if (!wanted(name)) return;
      if (blocked !== null) {
        await baseStep(name, async () => { throw new Error(`blocked by the refused history edit begin: ${blocked}`); });
        console.log(`FAIL ${verdicts.at(-1)!.step} blocked`);
        return;
      }
      await step(name, seed, async () => {
        await beginEdit(kvh);
        await eventually(async () => assert.ok((await rowIds()).some(id => id.includes("framework.history.editor")), "no editor rows after Edit"), 12_000);
        return run();
      });
      if (!verdicts.at(-1)!.pass && blocked === null) blocked = JSON.stringify(verdicts.at(-1)!.evidence).slice(0, 700);
    };
    const finalizeToDialog = async () => {
      await editorInputs().first().fill("3");
      await control("ui.timeTravel.accept").click();
      await eventually(async () => assert.ok(await control("shell.time-travel.finalize").isEnabled(), "finalize not enabled"), 60_000);
      await control("shell.time-travel.finalize").click();
    };
    await chain("history edit begin opens the editor for one mutation and shows the band", async () => {
      assert.ok(await control("ui.timeTravel.accept").isVisible(), "no Accept control");
      return { rows: await rowIds() };
    });
    await chain("history edit input changes the draft value", async () => {
      await editorInputs().first().fill("3");
      await eventually(async () => assert.equal(await editorInputs().first().inputValue(), "3"));
      return {};
    });
    await chain("history edit use selection takes the selected row as the reference", async () => {
      const reference = page.locator("[id$='framework.history.editor.input.item.objectId.chip.0.row']");
      const acceptRow = page.locator("[id$='framework.history.editor.accept.row']");
      const acceptOffered = () => acceptRow.evaluate(element => !element.matches("[aria-disabled=true],[disabled]") && element.querySelector("[aria-disabled=true],[disabled]") === null);
      assert.equal((await reference.innerText()).trim(), kvh, "the reference starts at the mutation's own object");
      assert.ok(!(await acceptOffered()), "Accept is offered before any input changed");
      await rowIn(pool(), ipe).locator("td").nth(1).click();
      await page.getByRole("button", { name: /Use selection|Auswahl verwenden/u }).first().click();
      await eventually(async () => assert.equal((await reference.innerText()).trim(), ipe, "the reference field does not show the selected row"));
      await eventually(async () => assert.ok(await acceptOffered(), "Accept stays disabled after the reference changed"));
      return { reference: (await reference.innerText()).trim() };
    });
    await chain("history edit withdraw removes a mutation from the replay and restore returns it", async () => {
      await control("ui.timeTravel.exit").click();
      const row = mutationRow(kvh);
      await row.getByRole("button", { name: l.withdraw, exact: true }).click();
      await eventually(async () => assert.match((await rows()).join("|"), /Withdrawn|Zurückgezogen/u));
      await control("ui.timeTravel.accept").click();
      await eventually(async () => assert.ok(await row.getByRole("button", { name: /Restore|Wiederherstellen/u }).isVisible(), "no Restore on the withdrawn mutation after Accept"), 90_000);
      await row.getByRole("button", { name: /Restore|Wiederherstellen/u }).click();
      await eventually(async () => assert.doesNotMatch((await rows()).join("|"), /Withdrawn|Zurückgezogen/u));
      return {};
    });
    await chain("history edit accept replays the edit and discard drops a draft", async () => {
      await editorInputs().first().fill("3");
      await control("ui.timeTravel.discard").click();
      await eventually(async () => assert.equal(await editorInputs().count(), 0, "discard kept the draft"));
      await beginEdit(kvh);
      await editorInputs().first().fill("3");
      await control("ui.timeTravel.accept").click();
      await eventually(async () => assert.ok(await control("shell.time-travel.finalize").isVisible()), 60_000);
      return {};
    });
    await chain("history edit finalize opens the finish dialog with Overwrite and New alternative", async () => {
      await finalizeToDialog();
      await eventually(async () => assert.ok(await page.getByRole("button", { name: /Overwrite|Überschreiben/u }).isVisible() && await page.getByRole("button", { name: /New alternative|Neue Alternative/u }).isVisible(), "dialog options missing"));
      return {};
    });
    await chain("history edit commit with Overwrite rewrites the history in place", async () => {
      await finalizeToDialog();
      await page.getByRole("button", { name: /Overwrite|Überschreiben/u }).click();
      await eventually(async () => assert.equal(await countCell(kvh).inputValue(), "3"), 60_000);
      return {};
    });
    for (let round = 0; round < Number(process.env.REPEAT ?? 8); round += 1) {
    blocked = null;
    await chain("history edit commit as New alternative keeps the original line", async () => {
      await finalizeToDialog();
      const before = (await alternatives()).length;
      await page.evaluate(() => (window as unknown as { __turns: unknown[] }).__turns.splice(0));
      spoken.splice(0);
      await page.getByRole("button", { name: /New alternative|Neue Alternative/u }).click();
      await eventually(async () => assert.ok((await alternatives()).length > before, "no new alternative"), 60_000).catch(async error => {
        console.log("PROBE stale", language, JSON.stringify({ rows: await rows(), alternatives: await alternatives() }));
        await page.locator("[id='framework.panel.history']").click(); await settle(1500);
        await page.locator("[id='framework.panel.history']").click(); await settle(3000);
        console.log("PROBE reopened", language, JSON.stringify({ rows: await rows(), alternatives: await alternatives() }));
        await dump("new-alternative"); throw error; });
      return {};
    });
    await chain("history edit back returns from the finish dialog to the review", async () => {
      await finalizeToDialog().catch(async error => { await dump("back"); throw error; });
      await page.keyboard.press("Escape");
      await eventually(async () => assert.ok(await control("shell.time-travel.finalize").isVisible()));
      assert.equal(await page.getByRole("button", { name: /Overwrite|Überschreiben/u }).count(), 0, "the dialog stayed open after Escape");
      const focused = await page.evaluate(() => { const active = document.activeElement as HTMLElement | null; return { id: active?.id ?? "", text: active?.innerText?.trim() ?? "", tag: active?.tagName ?? "" }; });
      assert.equal(focused.id, "shell.time-travel.finalize", `focus did not return to the finalize control: ${JSON.stringify(focused)}`);
      return { focused };
    });
    const later = s.kinds.filter(kind => kind !== kvh).slice(0, 8), bulk = later.flatMap(kind => Array.from({ length: Math.min(6, [...stock, ...reuseStock].find(row => row[language] === kind)?.availability ?? 1) }, () => kind));
    }
    await chain("history edit cancel replay then rerun keeps the edit through the commit", async () => {
      await editorInputs().first().fill("3");
      const arm = () => page.evaluate(() => {
        const host = window as unknown as { __cancel?: { clicked: boolean; armed: number; at: number; observer: MutationObserver } };
        host.__cancel?.observer.disconnect();
        const state = { clicked: false, armed: performance.now(), at: 0, observer: new MutationObserver(() => { const button = document.getElementById("shell.time-travel.cancel-replay"); if (button && !state.clicked) { state.clicked = true; state.at = performance.now() - state.armed; button.click(); } }) };
        state.observer.observe(document.body, { subtree: true, childList: true, attributes: true });
        host.__cancel = state;
      });
      const clicked = () => page.evaluate(() => (window as unknown as { __cancel: { clicked: boolean } }).__cancel.clicked);
      const revealedAfter = () => page.evaluate(() => (window as unknown as { __cancel: { at: number } }).__cancel.at);
      const fault = page.locator(`[id='${historyPrefix}framework.history.timeTravel.fault']`);
      const rerun = control("shell.time-travel.rerun"), finalize = control("shell.time-travel.finalize");
      await arm();
      await control("ui.timeTravel.accept").click();
      let landed = false, attempts = 0;
      for (; attempts < 5 && !landed; attempts++) {
        await eventually(async () => assert.ok(await clicked(), "the replay never showed Cancel replay"), 30_000);
        await eventually(async () => assert.ok(await fault.count() > 0 || (await control("shell.time-travel.cancel-replay").count() === 0 && await finalize.isEnabled()), "the replay neither finished nor reported the cancel"), 90_000);
        landed = await fault.count() > 0;
        if (!landed) {
          await control("ui.timeTravel.exit").click();
          await eventually(async () => assert.equal(await control("ui.timeTravel.exit").count(), 0, "the replay that finished before its cancel kept its session open"));
          await beginEdit(kvh);
          await eventually(async () => assert.ok((await rowIds()).some(id => id.includes("framework.history.editor")), "no editor rows after Edit"), 12_000);
          await editorInputs().first().fill("3");
          await arm();
          await control("ui.timeTravel.accept").click();
        }
      }
      assert.ok(landed, `the cancel never landed before the replay finished in ${attempts} attempts`);
      assert.match(await fault.innerText(), /cancel|abgebrochen/iu, "the cancelled replay shows no notice");
      await eventually(async () => assert.ok(await rerun.isEnabled(), "Replay again is not offered after the cancel"));
      assert.equal(await control("shell.time-travel.cancel-replay").count(), 0, "Cancel replay stayed after the cancel");
      assert.equal(await countCell(kvh).inputValue(), "1", "the cancelled replay still applied the edit");
      await rerun.click();
      await eventually(async () => assert.equal(await fault.count(), 0, "the rerun kept the cancelled notice"), 60_000);
      await eventually(async () => assert.ok(await control("shell.time-travel.cancel-replay").count() === 0 && await finalize.isEnabled(), "the rerun never finished the replay"), 90_000);
      await finalize.click();
      await page.getByRole("button", { name: /Overwrite|Überschreiben/u }).click();
      await eventually(async () => assert.equal(await countCell(kvh).inputValue(), "3", "the edit that survived cancel and rerun was not committed"), 60_000);
      await eventually(async () => assert.equal(await control("ui.timeTravel.exit").count(), 0, "session stayed open after the commit"));
      sameSet(await curatedNames(), [kvh, ...later]);
      return { commands: bulk.length + 1, attempts, revealedAfterMs: await revealedAfter().catch(() => null) };
    }, [kvh, ...bulk]);
    await chain("history edit exit after a finished replay restores the unedited document", async () => {
      await editorInputs().first().fill("3");
      await control("ui.timeTravel.accept").click();
      await eventually(async () => assert.equal(await countCell(kvh).inputValue(), "3", "the replay never showed the edit"), 60_000);
      await eventually(async () => assert.ok(await control("shell.time-travel.cancel-replay").count() === 0 && await control("shell.time-travel.finalize").isEnabled(), "the replay never finished"), 60_000);
      await control("ui.timeTravel.exit").click();
      await eventually(async () => assert.equal(await control("ui.timeTravel.exit").count(), 0, "session stayed open"));
      await eventually(async () => assert.equal(await countCell(kvh).inputValue(), "1", "exit kept the unfinalized edit"));
      assert.deepEqual(await curatedNames(), [kvh]);
      return {};
    });
  } finally {
    await s.shot("final").catch(() => undefined);
    await s.context.close();
  }
}

await runJourneys("history", journey);

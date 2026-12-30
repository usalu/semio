import type { Browser, Page } from "playwright";
import { join } from "node:path";
import { python } from "./command-python.ts";
import { out, runSteps, session, uiControl, verdicts } from "./journey-kit.ts";
import { assessProgressiveFind } from "./progressive-find-evidence.mjs";

const source = join(out, "progressive-find.pdf"), script = join(import.meta.dir, "progressive-find-oracle.py");
const built = Bun.spawnSync([...python, script, "fixture", source], { stdout: "pipe", stderr: "pipe", timeout: 120_000 });
const line = built.stdout.toString().split("\n").find(value => value.startsWith('{"pages"'));
let fixtureVerified = false;
if (built.exitCode === 0 && line) {
  const value = JSON.parse(line), expected = { AlphaNeedle: [2, 600], BetaNeedle: [3, 500, 639] };
  fixtureVerified = value.pages === 640 && JSON.stringify(value.queries) === JSON.stringify(expected) && ["mupdf", "pypdf"].every(reader => JSON.stringify(value.readers?.[reader]) === JSON.stringify(expected));
}

type Pane = Awaited<ReturnType<typeof session>>;
type Language = "en" | "de";
type Row = { supersededPendingEpoch: string | null; query: string; input: string | null; epoch: string; source: string; instance: string; document: string; revision: string; scanned: number; total: number; hits: number; complete: boolean; active: number | null; text: string; visible: boolean; live: string | null; role: string | null; page: number; at: number };

/** 🧾️ Captures bounded rendered status and the future actor-owned witness; absent attributes remain absent. */
async function record(page: Page) {
  await page.evaluate(() => {
    const state: any = { rows: [], raw: [], dropped: 0, pointer: null, ticks: [], tickDropped: 0, timer: 0, switchAt: -1, switchOld: null, switchLatest: null, armed: null };
    const selector = '[data-ui-node-key="pdf-view-matches"], [id$="/pdf-view-matches"]';
    const numeric = (value: string | null) => value !== null && /^\d+$/u.test(value) ? Number(value) : NaN;
    state.snapshot = () => {
      const node = document.querySelector(selector); if (!(node instanceof HTMLElement)) return null;
      const raw = { text: (node.textContent ?? "").trim(), at: performance.now() };
      const previous = state.raw.at(-1);
      if (!previous || previous.text !== raw.text) { if (state.raw.length < 512) state.raw.push(raw); else state.dropped++; }
      const query = node.getAttribute("data-semio-find-query"), epoch = node.getAttribute("data-semio-find-epoch"), owner = node.getAttribute("data-semio-find-document"), source = node.getAttribute("data-semio-find-source"), instance = node.getAttribute("data-semio-find-instance"), revision = node.getAttribute("data-semio-find-revision");
      const scanned = numeric(node.getAttribute("data-semio-find-scanned")), total = numeric(node.getAttribute("data-semio-find-total")), hits = numeric(node.getAttribute("data-semio-find-hits"));
      const completeText = node.getAttribute("data-semio-find-complete"), activeText = node.getAttribute("data-semio-find-active");
      if (!query || !epoch || !owner || !source || !instance || !revision || !Number.isSafeInteger(scanned) || !Number.isSafeInteger(total) || !Number.isSafeInteger(hits) || !["true", "false"].includes(completeText ?? "") || activeText === null || (activeText !== "none" && !/^\d+$/u.test(activeText))) return null;
      const field = document.querySelector('[data-ui-node-key="pdf-view-find"], [id$="/pdf-view-find"]');
      const input = field instanceof HTMLInputElement ? field : field?.querySelector("input");
      const pageText = (document.querySelector('[data-ui-node-key="pdf-view-page-count"], [id$="/pdf-view-page-count"]')?.textContent ?? "").trim();
      return { supersededPendingEpoch: node.getAttribute("data-semio-find-superseded-pending-epoch"), query, input: input?.value ?? null, epoch, source, instance, document: owner, revision, scanned, total, hits, complete: completeText === "true", active: activeText === "none" ? null : Number(activeText), text: raw.text, visible: node.getClientRects().length > 0 && getComputedStyle(node).visibility !== "hidden" && !node.closest('[aria-hidden="true"]'), live: node.getAttribute("aria-live"), role: node.getAttribute("role"), page: Number(pageText.match(/^(\d+)\s+(?:of|von)\s+\d+$/u)?.[1] ?? 0), at: raw.at };
    };
    state.capture = () => {
      const row = state.snapshot(); if (!row) return;
      const previous = state.rows.at(-1);
      if (previous && JSON.stringify({ ...previous, at: 0 }) === JSON.stringify({ ...row, at: 0 })) return;
      if (state.rows.length >= 512) { state.dropped++; return; }
      if (state.armed && state.switchAt < 0 && row.query === "BetaNeedle" && row.epoch !== state.armed.epoch) {
        state.switchAt = state.rows.length; state.switchOld = previous; state.switchLatest = row;
      }
      state.rows.push(row);
    };
    state.observer = new MutationObserver(state.capture);
    state.observer.observe(document, { subtree: true, childList: true, characterData: true, attributes: true });
    state.beginTicks = () => { state.ticks = []; state.tickDropped = 0; state.tickStart = performance.now(); state.timer = window.setInterval(() => { if (state.ticks.length < 1024) state.ticks.push(performance.now()); else state.tickDropped++; }, 100); };
    state.endTicks = () => { clearInterval(state.timer); const times = [state.tickStart, ...state.ticks, performance.now()]; return { maxGap: Math.max(0, ...times.slice(1).map((value: number, index: number) => value - times[index])), dropped: state.tickDropped }; };
    (window as any).__semioFindDraft = state; state.capture();
  });
}

/** 🔎️ Reads only a real mounted owner witness; it never infers an epoch from input text. */
async function current(page: Page): Promise<Row | null> { return page.evaluate(() => (window as any).__semioFindDraft.snapshot()); }
async function until(page: Page, predicate: (row: Row) => boolean, milliseconds = 30_000): Promise<Row | null> {
  const end = performance.now() + milliseconds;
  while (performance.now() < end) { const row = await current(page); if (row && predicate(row)) return row; await page.waitForTimeout(100); }
  return null;
}
async function setup(pane: Pane) {
  const opened = await pane.open(source, 300_000);
  if (!opened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error("open not confirmed: " + opened.notice);
  const input = pane.page.getByRole("textbox", { name: /^(Find in document|Im Dokument suchen)$/u }).first();
  if (!await input.isVisible().catch(() => false)) {
    const family = pane.page.locator('[data-ui-node-key="pdf-view-family-find"], [id$="/pdf-view-family-find"]').first();
    const toggle = family.locator('button, [role="button"]').first();
    if (await toggle.count()) await toggle.click();
  }
  await input.waitFor({ state: "visible", timeout: 15_000 });
  await record(pane.page); return input;
}

async function run(browser: Browser, language: Language) {
  const evidence: any = { locale: language, fixtureVerified, ownerWitnessAvailable: false, supersede: null, actions: {}, faults: 0, droppedEvidence: 0, errors: [], raw: {} };
  const withPane = async (label: string, work: (pane: Pane) => Promise<void>) => {
    let pane: Pane | undefined;
    try { pane = await session(browser, language === "en" ? "en-US" : "de-DE", "find-" + label + "-" + language, undefined, { consoleLimitBytes: 1_000_000 }); await work(pane); }
    catch (error) { evidence.errors.push({ phase: label, error: String(error).slice(0, 1000) }); }
    finally {
      if (pane) {
        evidence.raw[label] = await pane.page.evaluate(() => { const state = (window as any).__semioFindDraft; if (!state) return null; state.observer.disconnect(); clearInterval(state.timer); return { raw: state.raw, rows: state.rows, dropped: state.dropped }; }).catch(() => null);
        await pane.context.close(); const stats = pane.consoleStats(); evidence.faults += pane.faults.length; evidence.droppedEvidence += stats.dropped + stats.faultsDropped + (evidence.raw[label]?.dropped ?? 0);
      }
    }
  };
  if (fixtureVerified) {
    await withPane("supersede", async pane => {
      const input = await setup(pane); await input.fill("AlphaNeedle");
      const old = await until(pane.page, row => row.query === "AlphaNeedle" && !row.complete && row.hits >= 1);
      if (!old) return;
      evidence.ownerWitnessAvailable = true;
      await pane.page.evaluate(old => { (window as any).__semioFindDraft.armed = old; }, old);
      await input.fill("BetaNeedle");
      const latest = await until(pane.page, row => row.query === "BetaNeedle" && row.epoch !== old.epoch, 30_000);
      if (!latest) return;
      await until(pane.page, row => row.query === "BetaNeedle" && row.epoch === latest.epoch && row.complete, 60_000);
      const captured = await pane.page.evaluate(() => { const state = (window as any).__semioFindDraft; state.capture(); return { old: state.switchOld, latest: state.switchLatest, rows: state.switchAt < 0 ? [] : state.rows.slice(state.switchAt) }; });
      evidence.supersede = { old: captured.old, latest: captured.latest ? { ...captured.latest, acceptedWhileOldPending: captured.old?.query === "AlphaNeedle" && captured.old?.complete === false && captured.latest?.supersededPendingEpoch === captured.old?.epoch } : null, samples: captured.rows };
    });
    for (const [direction, query] of [["next", "BetaNeedle"], ["previous", "AlphaNeedle"]] as const) await withPane(direction, async pane => {
      const input = await setup(pane); await input.fill(query);
      const pending = await until(pane.page, row => row.query === query && !row.complete && row.hits >= 1 && row.active === null);
      if (!pending) return;
      evidence.ownerWitnessAvailable = true;
      const button = await uiControl(pane.page, "pdf-view-find-" + direction);
      if (!await button.isEnabled()) return;
      await button.evaluate(element => {
        element.addEventListener("pointerdown", event => {
          const state = (window as any).__semioFindDraft, row = state.snapshot();
          state.pointer = row ? { ...row, enabled: !(element as HTMLButtonElement).disabled && element.getAttribute("aria-disabled") !== "true", trusted: event.isTrusted } : null;
        }, { once: true, capture: true });
      });
      await pane.page.evaluate(() => (window as any).__semioFindDraft.beginTicks());
      const started = performance.now();
      await button.click({ timeout: 10_000 });
      const pointer = await pane.page.evaluate(() => (window as any).__semioFindDraft.pointer);
      if (!pointer) return;
      const result = await until(pane.page, row => row.query === query && row.epoch === pointer.epoch && row.complete && row.active !== null && row.page > 0, 30_000);
      await pane.page.waitForTimeout(500);
      const settled = await current(pane.page), tick = await pane.page.evaluate(() => (window as any).__semioFindDraft.endTicks());
      evidence.actions[direction] = { pointerDown: pointer, result: settled ?? result, elapsedMs: Math.round(performance.now() - started), maxHeartbeatGapMs: Math.round(tick.maxGap), dropped: tick.dropped };
    });
  }
  const result = assessProgressiveFind(evidence);
  await Bun.write(join(out, "progressive-find-" + language + ".json"), JSON.stringify({ ...evidence, assessment: result }, null, 2));
  verdicts.push({ step: language + ": progressive Find preserves latest ownership and pending navigation", pass: result.pass, evidence: { assessment: result, errors: evidence.errors, fixtureVerified, detailed: "progressive-find-" + language + ".json" } });
}

await runSteps(["en", "de"], { en: browser => run(browser, "en"), de: browser => run(browser, "de") });

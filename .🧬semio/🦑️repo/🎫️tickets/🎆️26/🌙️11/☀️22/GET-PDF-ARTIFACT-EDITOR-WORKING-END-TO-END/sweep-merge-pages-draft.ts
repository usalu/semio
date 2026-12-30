import type { Browser } from "playwright";
import { join } from "node:path";
import { python } from "./command-python.ts";
import { consoleVerdict, fixtures, out, reveal, runSteps, session, uiControl, verdicts } from "./journey-kit.ts";

type Pane = Awaited<ReturnType<typeof session>>;
type Language = "en" | "de";

async function counter(pane: Pane, current: number | null, total: number) {
  await pane.page.waitForFunction(([expected, count]) => {
    const node = document.querySelector('[data-ui-node-key="pdf-view-page-count"], [id$="/pdf-view-page-count"]');
    const match = /^(\d+)\s+(?:of|von)\s+(\d+)$/u.exec(node?.textContent?.trim() ?? "");
    return !!match && Number(match[1]) >= 1 && Number(match[1]) <= count && (expected === null || Number(match[1]) === expected) && Number(match[2]) === count;
  }, [current, total], { timeout: 90_000 });
}

async function mergeControl(pane: Pane) {
  await pane.showTab("pdf.object");
  const key = "pdf-merge-pick";
  if (!await reveal(pane.page, "pdf.object", '[data-ui-node-key="' + key + '"], [id$="/' + key + '"]')) throw new Error("merge action unavailable: " + key);
  const control = await uiControl(pane.page, key);
  if (!await control.isVisible()) throw new Error("merge action hidden: " + key);
  return control;
}

async function run(browser: Browser, language: Language) {
  const folder = join(fixtures, "merge-pages", language);
  const script = join(import.meta.dir, "merge-pages-neutral.py");
  const invoke = (...args: string[]) => {
    const result = Bun.spawnSync([...python, script, ...args], { stdout: "pipe", stderr: "pipe" });
    return { ok: result.exitCode === 0, output: result.stdout.toString().slice(-1800), error: result.stderr.toString().slice(-1000) };
  };
  const pane = await session(browser, language === "en" ? "en-US" : "de-DE", "merge-pages-draft-" + language);
  const evidence = { phase: "fixture", source: false, target: false, merged: false, reopened: false, details: [] as string[], beforeCurrent: 0, beforeTotal: 0, mergedTotal: 0, reopenedTotal: 0, opened: false, picker: false, historyRequested: process.env.PDF_MERGE_HISTORY === "1", undone: false, redone: false, error: "" };
  const check = (path: string, stage: string) => {
    const result = invoke("check", path, stage);
    evidence.details.push(result.output);
    if (!result.ok) throw new Error(stage + " PDF oracle failed: " + result.error);
  };
  try {
    const created = invoke("fixture", folder);
    evidence.details.push(created.output);
    if (!created.ok) throw new Error("fixture creation failed: " + created.error);
    evidence.source = true; evidence.target = true;
    evidence.phase = "open-target";
    const opened = await pane.open(join(folder, "target.pdf"));
    if (!opened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error("target open not confirmed: " + opened.notice);
    evidence.opened = true;
    await counter(pane, 1, 3);
    await (await uiControl(pane.page, "pdf-view-next")).click();
    await counter(pane, 2, 3);
    evidence.beforeCurrent = 2; evidence.beforeTotal = 3;
    evidence.phase = "merge";
    const control = await mergeControl(pane);
    const [chooser] = await Promise.all([pane.page.waitForEvent("filechooser", { timeout: 30_000 }), control.click()]);
    await chooser.setFiles(join(folder, "source.pdf")); evidence.picker = true;
    await counter(pane, null, 5); evidence.mergedTotal = 5;
    evidence.phase = "save";
    const saved = await pane.save(language + "-merged.pdf", 180_000);
    if (!saved.bytes.byteLength) throw new Error("empty merge Save");
    check(saved.path, "merged"); evidence.merged = true;
    if (process.env.PDF_MERGE_HISTORY === "1") {
      evidence.phase = "undo";
      if (await pane.press("undo", true) !== "ok") throw new Error("merge undo unavailable");
      await counter(pane, null, 3);
      const undone = await pane.save(language + "-merge-undone.pdf", 180_000);
      if (!undone.bytes.byteLength) throw new Error("empty undo Save");
      check(undone.path, "target"); evidence.undone = true;
      evidence.phase = "redo";
      if (await pane.press("redo", true) !== "ok") throw new Error("merge redo unavailable");
      await counter(pane, null, 5);
      const redone = await pane.save(language + "-merge-redone.pdf", 180_000);
      if (!redone.bytes.byteLength) throw new Error("empty redo Save");
      check(redone.path, "merged"); evidence.redone = true;
    }
    evidence.phase = "reopen";
    const reopened = await pane.open(saved.path);
    if (!reopened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error("saved PDF reopen not confirmed: " + reopened.notice);
    await counter(pane, null, 5); evidence.reopenedTotal = 5;
    const savedAgain = await pane.save(language + "-merged-reopened.pdf", 180_000);
    if (!savedAgain.bytes.byteLength) throw new Error("empty reopened Save");
    check(savedAgain.path, "merged"); evidence.reopened = true;
    evidence.phase = "complete";
  } catch (error) {
    evidence.error = String(error).slice(0, 1000);
  } finally {
    verdicts.push({ step: language + ": public PDF page merge survives Save and reopen", pass: evidence.phase === "complete" && evidence.error === "", evidence });
    try { consoleVerdict(language + " page merge", pane); } finally { await pane.context.close(); }
  }
}

await runSteps(["en", "de"], { en: browser => run(browser, "en"), de: browser => run(browser, "de") });

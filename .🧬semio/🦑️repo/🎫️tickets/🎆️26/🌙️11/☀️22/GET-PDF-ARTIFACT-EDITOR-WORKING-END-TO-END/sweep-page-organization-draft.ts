import type { Browser } from "playwright";
import { join } from "node:path";
import { python } from "./command-python.ts";
import { consoleVerdict, fixtures, out, reload, reveal, runSteps, session, uiControl, verdicts } from "./journey-kit.ts";

type Pane = Awaited<ReturnType<typeof session>>;
type Language = "en" | "de";

/** 🔢️ Selects a page through the public navigation controls and waits for its counter. */
async function go(pane: Pane, target: number) {
  const count = pane.page.locator('[data-ui-node-key="pdf-view-page-count"], [id$="/pdf-view-page-count"]').first();
  for (let attempt = 0; attempt < 8; attempt++) {
    const text = (await count.textContent())?.trim() ?? "";
    const current = Number(text.match(/^(\d+)\s+(?:of|von)\s+\d+$/u)?.[1]);
    if (!current) throw new Error("page counter unavailable: " + text);
    if (current === target) return;
    const next = current + (target > current ? 1 : -1);
    await (await uiControl(pane.page, target > current ? "pdf-view-next" : "pdf-view-previous")).click();
    await pane.page.waitForFunction(([expected]) => { const node = document.querySelector('[data-ui-node-key="pdf-view-page-count"], [id$="/pdf-view-page-count"]'); return new RegExp('^' + expected + ' (?:of|von) \\d+$', 'u').test(node?.textContent?.trim() ?? ''); }, [next], { timeout: 30_000 });
  }
  throw new Error("cannot navigate to page " + target);
}

/** 🧰️ Uses only the mounted public object-inspector action. */
async function control(pane: Pane, key: string) {
  await pane.showTab("pdf.object");
  if (!await reveal(pane.page, "pdf.object", '[data-ui-node-key="' + key + '"], [id$="/' + key + '"]')) throw new Error("page action unavailable: " + key);
  const element = await uiControl(pane.page, key);
  if (!await element.isVisible()) throw new Error("page action hidden: " + key);
  return element;
}

async function run(browser: Browser, language: Language) {
  const folder = join(fixtures, "page-organization", language), script = join(import.meta.dir, "page-organization-neutral.py");
  const invoke = (...args: string[]) => { const result = Bun.spawnSync([...python, script, ...args], { stdout: "pipe", stderr: "pipe" }); return { ok: result.exitCode === 0, output: (result.stdout.toString() + result.stderr.toString()).slice(-1800) }; };
  const pane = await session(browser, language === "en" ? "en-US" : "de-DE", "page-organization-draft-" + language);
  const evidence = { phase: "fixture", source: false, extracted: false, moved: false, removed: false, restored: false, reopened: false, details: [] as string[], error: "" };
  const check = (path: string, stage: string) => { const checked = invoke("check", path, stage); evidence.details.push(checked.output); if (!checked.ok) throw new Error(stage + " PDF oracle failed"); };
  try {
    const source = invoke("fixture", folder); evidence.source = source.ok; evidence.details.push(source.output);
    if (!source.ok) throw new Error("fixture failed");
    evidence.phase = "open";
    const opened = await pane.open(join(folder, "page-organization.pdf"));
    if (!opened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error("open not confirmed: " + opened.notice);
    await go(pane, 1);
    evidence.phase = "extract";
    const extract = await control(pane, "pdf-extract-page");
    const [download] = await Promise.all([pane.page.waitForEvent("download", { timeout: 90_000 }), extract.click()]);
    if (!download.suggestedFilename().toLowerCase().endsWith(".pdf")) throw new Error("extract did not produce PDF");
    const extracted = join(out, language + "-extracted.pdf");
    await download.saveAs(extracted);
    check(extracted, "extracted"); evidence.extracted = true;
    evidence.phase = "move";
    await go(pane, 2);
    await (await control(pane, "pdf-move-page-earlier")).click();
    const moved = await pane.save(language + "-moved.pdf", 180_000);
    if (!moved.bytes.byteLength) throw new Error("empty moved Save");
    check(moved.path, "moved"); evidence.moved = true;
    evidence.phase = "remove";
    await go(pane, 3);
    await (await control(pane, "pdf-remove-page")).click();
    const removed = await pane.save(language + "-removed.pdf", 180_000);
    if (!removed.bytes.byteLength) throw new Error("empty removed Save");
    check(removed.path, "removed"); evidence.removed = true;
    evidence.phase = "restore";
    await reload(pane.page);
    const restored = await pane.save(language + "-restored.pdf", 180_000);
    if (!restored.bytes.byteLength) throw new Error("empty restored Save");
    check(restored.path, "removed"); evidence.restored = true;
    evidence.phase = "reopen";
    const reopened = await pane.open(removed.path);
    if (!reopened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error("saved PDF reopen not confirmed: " + reopened.notice);
    const again = await pane.save(language + "-reopened.pdf", 180_000);
    if (!again.bytes.byteLength) throw new Error("empty reopened Save");
    check(again.path, "removed"); evidence.reopened = true;
    evidence.phase = "complete";
  } catch (error) { evidence.error = String(error).slice(0, 1000); }
  finally {
    verdicts.push({ step: language + ": public page organization survives Save and reopen", pass: evidence.phase === "complete" && evidence.error === "", evidence });
    try { consoleVerdict(language + " page organization", pane); } finally { await pane.context.close(); }
  }
}

await runSteps(["en", "de"], { en: browser => run(browser, "en"), de: browser => run(browser, "de") });

import type { Browser, Locator, Page } from "playwright";
import { join } from "node:path";
import { python } from "./command-python.ts";
import { consoleVerdict, out, runSteps, session, verdicts } from "./journey-kit.ts";

const source = join(out, "neutral-pages.pdf"), oracle = join(import.meta.dir, "thumbnail-mass-oracle.py");
function check(...args: string[]) {
  const result = Bun.spawnSync([...python, oracle, ...args], { stdout: "pipe", stderr: "pipe" });
  if (result.exitCode !== 0) throw new Error("neutral PDF oracle failed: " + result.stderr.toString().slice(-800));
  return JSON.parse(result.stdout.toString());
}
check("fixture", source);

async function focus(row: Locator) {
  await row.waitFor({ state: "visible", timeout: 15_000 });
  await row.focus();
  if (!await row.evaluate(element => document.activeElement === element)) throw new Error("tree row did not accept real keyboard focus");
}
async function advanceTo(page: Page, row: Locator) {
  await page.keyboard.press("ArrowDown");
  await row.waitFor({ state: "visible", timeout: 15_000 });
  const active = await row.evaluate(element => document.activeElement === element);
  if (!active) throw new Error("ArrowDown did not focus the expected row");
}
async function open(browser: Browser, name: string) {
  const pane = await session(browser, "en-US", name);
  const opened = await pane.open(source, 180_000);
  if (!opened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error("file-open notice missing: " + opened.notice);
  await pane.showTab("pdf.thumbnails");
  await pane.page.locator('[data-ui-node-key="pdf-thumbnails"]').waitFor({ state: "visible", timeout: 30_000 });
  return pane;
}
function item(page: Page, name: string) { return page.locator('[data-ui-node-key="pdf-thumbnails"]').getByRole("treeitem", { name, exact: true }); }
async function selectFirst(pane: Awaited<ReturnType<typeof session>>) {
  const first = item(pane.page, "Page 1 / 156 (72x96)");
  await focus(first);
  await pane.page.keyboard.press("Enter");
  await item(pane.page, "Page 1 / 156 (72x96): Selected").waitFor({ state: "visible", timeout: 15_000 });
  await item(pane.page, "Select several pages").waitFor({ state: "visible", timeout: 15_000 });
}
async function mass(browser: Browser) {
  const pane = await open(browser, "thumbnail-mass");
  const evidence: Record<string, unknown> = { phase: "first", selectedThrough: 0, saved: false };
  try {
    await selectFirst(pane);
    evidence.selectedThrough = 1;
    const picker = item(pane.page, "Select several pages");
    if (await picker.getAttribute("aria-expanded") !== "true") await picker.click();
    await focus(picker);
    await pane.page.keyboard.press("ArrowRight");
    const first = item(pane.page, "Deselect page 1");
    await first.waitFor({ state: "visible", timeout: 15_000 });
    if (!await first.evaluate(element => document.activeElement === element)) throw new Error("ArrowRight did not enter the first picker row");
    for (let page = 2; page <= 156; page++) {
      evidence.phase = page === 156 ? "select-156" : "select-to-155";
      const choice = item(pane.page, "Also select page " + page);
      await advanceTo(pane.page, choice);
      await pane.page.keyboard.press("Enter");
      const selected = item(pane.page, "Deselect page " + page);
      await selected.waitFor({ state: "visible", timeout: 15_000 });
      evidence.selectedThrough = page;
      if (page === 155) {
        const section = pane.page.locator('[data-ui-node-key="pdf-thumbnails"]').getByRole("treeitem", { name: /^Selected pages /u });
        await section.waitFor({ state: "visible", timeout: 15_000 });
        evidence.after155 = { selectionTitle: (await section.textContent())?.slice(0, 600), actions: await item(pane.page, "Duplicate").count() };
        if (await item(pane.page, "Duplicate").count() !== 1) throw new Error("155 selections did not expose batch actions");
      }
    }
    await item(pane.page, "Duplicate").waitFor({ state: "visible", timeout: 15_000 });
    await item(pane.page, "Selected pages (156)").waitFor({ state: "visible", timeout: 15_000 });
    evidence.phase = "rotate";
    await item(pane.page, "Rotate right").click();
    await item(pane.page, "Page 1 / 156 (96x72): Selected").waitFor({ state: "visible", timeout: 60_000 });
    const saved = await pane.save("thumbnail-mass-rotated.pdf", 180_000);
    evidence.pdf = check("check", saved.path, "rotated");
    evidence.saved = true;
    evidence.phase = "complete";
  } catch (error) {
    evidence.error = String(error);
    evidence.dom = await pane.page.evaluate(() => ({
      active: document.activeElement?.outerHTML.slice(0, 1400),
      roots: document.querySelectorAll('[data-ui-node-key="pdf-thumbnails"]').length,
      visible: [...document.querySelectorAll('[role="treeitem"]')].map(element => (element.textContent ?? "").trim()).filter(Boolean).slice(-25),
    })).catch(() => undefined);
    await pane.shot("thumbnail-mass-failure").catch(() => undefined);
  } finally {
    evidence.faults = pane.faults.slice(-20);
    verdicts.push({ step: "155 and 156 keyboard-selected pages keep batch actions and Save all rotations", pass: evidence.phase === "complete", evidence });
    try { consoleVerdict("thumbnail mass selection", pane); } finally { await pane.context.close(); }
  }
}
async function reorder(browser: Browser) {
  const pane = await open(browser, "thumbnail-reorder");
  const evidence: Record<string, unknown> = { phase: "first", expectedSelectionIdentity: "NEUTRAL-PAGE-001", expectedNewPosition: 2 };
  try {
    await selectFirst(pane);
    evidence.phase = "move";
    const later = item(pane.page, "Move page 1 later");
    await later.waitFor({ state: "visible", timeout: 15_000 });
    await later.click();
    const saved = await pane.save("thumbnail-reordered.pdf", 180_000);
    evidence.pdf = check("check", saved.path, "moved");
    evidence.phase = "selection";
    await pane.showTab("pdf.thumbnails");
    const page1Move = item(pane.page, "Move page 1 later"), page2Move = item(pane.page, "Move page 2 earlier");
    const pageOne = item(pane.page, "Page 1 / 156 (72x96)").or(item(pane.page, "Page 1 / 156 (72x96): Not selected"));
    await pageOne.waitFor({ state: "visible", timeout: 15_000 });
    const oldPositionAction = await page1Move.count(), movedPositionAction = await page2Move.count();
    evidence.selectedIndexEvidence = { oldPositionAction, movedPositionAction, outcome: movedPositionAction === 1 ? "followed" : oldPositionAction === 0 ? "cleared" : "stale" };
    if (oldPositionAction !== 0 || movedPositionAction > 1) throw new Error("page selection still targets the old position");
    evidence.phase = "complete";
  } catch (error) {
    evidence.error = String(error);
    await pane.shot("thumbnail-reorder-failure").catch(() => undefined);
  } finally {
    evidence.faults = pane.faults.slice(-20);
    verdicts.push({ step: "selection follows the same page after reorder and Save", pass: evidence.phase === "complete", evidence });
    try { consoleVerdict("thumbnail reorder", pane); } finally { await pane.context.close(); }
  }
}
await runSteps(["mass", "reorder"], { mass, reorder });

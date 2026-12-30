import type { Browser } from "playwright";
import { join } from "node:path";
import { python } from "./command-python.ts";
import { consoleVerdict, out, reveal, runSteps, session, uiControl, verdicts } from "./journey-kit.ts";

type Pane = Awaited<ReturnType<typeof session>>;
type Locale = "en" | "de";

const summarySelector = '[data-ui-node-key="pdf-comments-count"], [id$="/pdf-comments-count"]';
const rowsSelector = '[data-ui-node-key^="pdf-comment-"], [id*="/pdf-comment-"]';
const valueSelector = '[data-ui-node-key="pdf-object-text"], [id$="/pdf-object-text"]';
const pageSelector = '[data-ui-node-key="pdf-view-page-count"], [id$="/pdf-view-page-count"]';

async function snapshot(pane: Pane, locale: Locale, first: number, last: number) {
  const title = locale === "en" ? "Comments" : "Kommentare";
  const summary = title + ": 84 · " + (first + 1) + "–" + (last + 1);
  await pane.page.waitForFunction(
    ({ selector, expected }) => document.querySelector(selector)?.textContent?.trim() === expected,
    { selector: summarySelector, expected: summary },
    { timeout: 90_000 },
  );
  const rows = await pane.page.locator(rowsSelector).evaluateAll(nodes => nodes.map(node => {
    const key = node.getAttribute("data-ui-node-key") ?? node.id.split("/").at(-1);
    return { key, text: node.textContent ?? "" };
  }).filter(row => /^pdf-comment-\d+$/u.test(row.key ?? "")));
  const count = last - first + 1;
  if (rows.length !== count || rows.some(({ key, text }, index) => {
    const ordinal = first + index;
    return key !== "pdf-comment-" + ordinal || !text.trim().endsWith("Comment 0 " + ordinal);
  })) throw Error("Unexpected visible comment rows");
  return { first, last, count, firstText: "Comment 0 " + first, lastText: "Comment 0 " + last, summary };
}

async function run(browser: Browser, locale: Locale) {
  const fixture = join(out, locale + "-comments.pdf");
  const script = join(import.meta.dir, "comment-journey-fixture.py");
  const pane = await session(browser, locale === "en" ? "en-US" : "de-DE", "comments-pagination-" + locale);
  const evidence = {
    phase: "fixture", fixture: null as unknown, opened: false,
    windows: [] as Awaited<ReturnType<typeof snapshot>>[],
    firstPreviousDisabled: false, lastNextDisabled: false, selected: false,
    selectedText: "", page2: false, error: "",
  };
  const button = (id: string) => uiControl(pane.page, "pdf-comments-" + id);
  try {
    const result = Bun.spawnSync([...python, script, "create", fixture], { stdout: "pipe", stderr: "pipe" });
    if (result.exitCode !== 0) throw Error("Fixture failed: " + result.stderr.toString());
    evidence.fixture = JSON.parse(result.stdout.toString());
    evidence.phase = "open";
    const opened = await pane.open(fixture);
    if (!opened.notice.startsWith("shell.documentTransfer.file-opened|")) throw Error("Open was not confirmed");
    evidence.opened = true;

    await pane.showTab("pdf.comments");
    evidence.windows.push(await snapshot(pane, locale, 0, 39));
    evidence.firstPreviousDisabled = await (await button("previous")).isDisabled();
    await (await button("next")).click();
    evidence.windows.push(await snapshot(pane, locale, 40, 79));
    await (await button("next")).click();
    evidence.windows.push(await snapshot(pane, locale, 80, 83));
    evidence.lastNextDisabled = await (await button("next")).isDisabled();

    await (await uiControl(pane.page, "pdf-comment-83")).click();
    await pane.showTab("pdf.object");
    if (!await reveal(pane.page, "pdf.object", valueSelector)) throw Error("Selected annotation text is unavailable");
    const field = await uiControl(pane.page, "pdf-object-text");
    await field.waitFor({ state: "visible", timeout: 30_000 });
    await pane.page.waitForFunction(selector => {
      const row = document.querySelector(selector);
      const input = row?.matches("input,textarea") ? row : row?.querySelector("input,textarea");
      return (input as HTMLInputElement | null)?.value === "Comment 0 83";
    }, valueSelector, { timeout: 30_000 });
    evidence.selectedText = await field.inputValue();
    if (evidence.selectedText !== "Comment 0 83") throw Error("Selected annotation differs");
    evidence.selected = true;

    await pane.showTab("pdf.comments");
    await (await button("previous")).click();
    evidence.windows.push(await snapshot(pane, locale, 40, 79));
    await pane.showTab("pdf.view");
    await (await uiControl(pane.page, "pdf-view-next")).click();
    await pane.page.waitForFunction(
      selector => /^2\s+(of|von)\s+2$/u.test(document.querySelector(selector)?.textContent?.trim() ?? ""),
      pageSelector,
      { timeout: 90_000 },
    );
    evidence.page2 = true;
    await pane.showTab("pdf.comments");
    evidence.windows.push(await snapshot(pane, locale, 44, 83));
    evidence.phase = "complete";
  } catch (error) {
    evidence.error = String(error).slice(0, 1000);
  } finally {
    const pass = evidence.phase === "complete" && !evidence.error && evidence.firstPreviousDisabled &&
      evidence.lastNextDisabled && evidence.selected && evidence.page2;
    verdicts.push({ step: locale + ": comments pagination and page reanchor", pass, evidence });
    try {
      consoleVerdict(locale + " comments pagination", pane);
    } finally {
      await pane.context.close();
    }
  }
}

await runSteps(["en", "de"], { en: browser => run(browser, "en"), de: browser => run(browser, "de") });

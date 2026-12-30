import type { Browser } from "playwright";
import { fixture, oracle, runSteps, session, verdicts, consoleVerdict } from "./journey-kit.ts";
async function smoke(browser: Browser) {
 const pane = await session(browser, "en-US", "milestone");
 try {
  const opened = await pane.open(fixture);
  const rows = await pane.pageRows();
  const titleDom = await pane.page.evaluate(() => [...document.querySelectorAll('[data-ui-node-key*="pdf-page-title"], [id*="pdf-page-title"]')].slice(0, 20).map(node => ({ tag: node.tagName, id: node.id, key: node.getAttribute('data-ui-node-key'), slot: node.getAttribute('data-slot'), collapsed: node.getAttribute('data-collapsed'), label: node.getAttribute('aria-label') })));
  const openedOk = opened.notice.startsWith("shell.documentTransfer.file-opened|") && rows.includes("Page 1 / 2") && rows.includes("Page 2 / 2");
  verdicts.push({ step: "Open the two-page source", pass: openedOk, evidence: { opened, rows, titleDom } });
  if (!openedOk) return;
  const marker = "Milestone edited text";
  const action = await pane.insertText(marker);
  const visible = await pane.shows(marker);
  await pane.shot("milestone-edited");
  const saved = await pane.save("milestone-edited.pdf");
  const read = oracle("text", saved.path, "1", marker, "Original Title");
  verdicts.push({ step: "Edit and download a valid PDF", pass: visible && saved.bytes.byteLength > 0 && read.ok, evidence: { action, visible, bytes: saved.bytes.byteLength, suggested: saved.suggested, reader: read.output } });
  const reopened = await pane.open(saved.path);
  const retained = await pane.shows(marker);
  const restoredRows = await pane.pageRows();
  await pane.shot("milestone-reopened");
  verdicts.push({ step: "Reopen the downloaded edited PDF", pass: reopened.notice.startsWith("shell.documentTransfer.file-opened|") && retained && restoredRows.includes("Page 1 / 2") && restoredRows.includes("Page 2 / 2"), evidence: { reopened, retained, restoredRows } });
  consoleVerdict("milestone", pane);
 } finally { await pane.context.close(); }
}
await runSteps(["smoke"], { smoke });

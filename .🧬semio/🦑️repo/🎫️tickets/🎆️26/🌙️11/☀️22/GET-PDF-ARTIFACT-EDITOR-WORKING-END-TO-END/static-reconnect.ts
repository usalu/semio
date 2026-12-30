import type { Browser } from "playwright";
import { fixture, oracle, reload, runSteps, session, verdicts } from "./journey-kit.ts";
import cases from "./static-reconnect-cases.json" with { type: "json" };

type ReconnectCase = Omit<(typeof cases)[number], "language" | "locale"> & { language: "en" | "de"; locale: "en-US" | "de-DE" };

/** 🔌️ Verifies an open editor can change, save and persist a local PDF during temporary connectivity loss. */
async function reconnect(browser: Browser, test: ReconnectCase) {
  const { language, locale, title, body } = test;
  const pane = await session(browser, locale, `reconnect-${language}`);
  try {
    const original = await pane.open(fixture);
    if (!original.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error(original.notice);
    await pane.showTab("pdf.object");
    await pane.context.setOffline(true);
    await pane.page.waitForFunction(() => !navigator.onLine);
    const started = Date.now();
    await pane.setTitle(language, title);
    const inserted = await pane.insertText(body);
    const offline = await pane.save(`${language}-disconnected.pdf`);
    const checkedOffline = oracle("text", offline.path, "1", body, title);
    verdicts.push({
      step: `${language}: displays and exports a PDF edit while disconnected`,
      pass: inserted.visible && offline.bytes.byteLength > 0 && checkedOffline.ok && await pane.page.evaluate(() => !navigator.onLine),
      evidence: { paint: inserted.visible, bytes: offline.bytes.byteLength, elapsedMs: Date.now() - started, reader: checkedOffline.output },
    });
    await pane.context.setOffline(false);
    await pane.page.waitForFunction(() => navigator.onLine);
    await reload(pane.page);
    await pane.showTab("pdf.object");
    const visibleTitle = await pane.titleValue(language);
    const restored = await pane.save(`${language}-reconnected.pdf`);
    const checkedRestored = oracle("text", restored.path, "1", body, title);
    verdicts.push({
      step: `${language}: reconnects and reloads the locally saved edit`,
      pass: visibleTitle === title && restored.bytes.byteLength > 0 && checkedRestored.ok && pane.faults.length === 0,
      evidence: { visibleTitle, bytes: restored.bytes.byteLength, reader: checkedRestored.output, faults: pane.faults },
    });
  } finally {
    await pane.close();
  }
}

const handlers = Object.fromEntries((cases as ReconnectCase[]).map(test => [test.language, (browser: Browser) => reconnect(browser, test)]));
await runSteps(Object.keys(handlers), handlers);

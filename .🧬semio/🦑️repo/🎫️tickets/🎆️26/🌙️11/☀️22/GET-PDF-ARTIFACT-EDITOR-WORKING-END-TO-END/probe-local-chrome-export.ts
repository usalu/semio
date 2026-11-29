import { writeFile } from "node:fs/promises";
import { join } from "node:path";
import { chromium, fixture, out, session } from "./journey-kit.ts";
import { saveThroughChrome } from "./probe-pdf-live-export.ts";

/** 📥️ Exercises the shared chrome download helper on the real standalone PDF editor. */
const browser = await chromium.launch();
try {
  const pane = await session(browser, "en-US", "chrome-export");
  const opened = await pane.open(fixture);
  if (!opened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error(opened.notice);
  const markers = ["Local PDF chrome line one", "Local PDF chrome line two"];
  for (const [index, text] of markers.entries()) {
    await pane.act("insert-text", { page: "1", x: "72", y: String(700 - index * 34), text, height: "14" });
    await pane.page.getByRole("button", { name: `Text: ${text}`, exact: true }).waitFor({ state: "visible", timeout: 30_000 });
  }
  const result = await saveThroughChrome(pane.page, ...markers);
  await writeFile(join(out, "local-chrome-export.json"), JSON.stringify({ opened, result, faults: pane.faults }, null, 2));
  process.exitCode = result.pass && pane.faults.length === 0 ? 0 : 1;
} finally {
  await browser.close();
}

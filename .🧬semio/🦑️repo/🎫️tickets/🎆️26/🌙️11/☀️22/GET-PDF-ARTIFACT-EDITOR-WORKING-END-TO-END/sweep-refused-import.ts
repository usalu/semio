import type { Browser } from "playwright";
import { join } from "node:path";
import { fixtures, runSteps, session, verdicts } from "./journey-kit.ts";

/** 🚪️ A refused import leaves the editor usable: merge a 5 MB PDF, then edit and save the document that is open. The merge may succeed or be refused; either way the next edit paints and Save delivers a file.
 * Usage: `PDF_PANE_URL=<static site> sh run-one.sh <name> sweep-refused-import`, after `sweep-large-edits.ts` built the fixtures.
 * @see ./WAVE-4/merge/REPORT.md */
const base = join(fixtures, "batch2", "tools.pdf");
const big = join(fixtures, "large-edit", "merge-5mb.pdf");

async function merge(browser: Browser) {
  const pane = await session(browser, "en-US", "refused-import");
  try {
    await pane.open(base, 300_000);
    await pane.page.waitForTimeout(4000);
    const [chooser] = await Promise.all([pane.page.waitForEvent("filechooser", { timeout: 30_000 }), pane.act("merge-pick", { page: "5", extra: "" })]);
    await chooser.setFiles(big);
    await pane.page.waitForTimeout(30_000);
    const notices = await pane.notices();
    const before = JSON.stringify(await pane.canvasHash());
    await pane.act("insert-text", { page: "1", x: "200", y: "700", text: "AFTER IMPORT", height: "36" }).catch(() => undefined);
    await pane.page.waitForTimeout(5000);
    const painted = JSON.stringify(await pane.canvasHash()) !== before;
    const saved = await pane.save("after-import.pdf", 120_000).then(file => file.bytes.byteLength, error => String(error).slice(0, 200));
    await pane.shot("refused-import");
    verdicts.push({ step: "refused import leaves the editor usable", pass: painted && typeof saved === "number" && saved > 0, evidence: { notices: notices.slice(-3), painted, saved, faults: pane.faults.slice(-4) } });
  } finally {
    await pane.context.close();
  }
}

await runSteps(["merge"], { merge });

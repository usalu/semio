import type { Browser } from "playwright";
import { fixture, runSteps, session, out } from "./journey-kit.ts";

/** 🔬️ Diagnostic: reopen a saved file after `plain` (insert text only), `keyboard` (+ move row) or `drag` (+ thumbnail drag); prints notices, dialogs and the visible prompt text. */
async function probe(browser: Browser, variant: "plain" | "keyboard" | "drag") {
  const pane = await session(browser, "en-US", `probe-${variant}`, undefined, { retirementDiagnostics: true });
  try {
    await pane.open(fixture);
    for (const deadline = Date.now() + 30_000; !(await pane.pageRows()).some(row => /\/ 2$/u.test(row)) && Date.now() < deadline;) await pane.page.waitForTimeout(500);
    await pane.insertText("Move Marker", "1");
    const strip = pane.page.getByRole("tree").filter({ has: pane.page.locator(`[id^="window:pdf.thumbnails/"]`) }).first();
    if (variant !== "plain") {
      const row = strip.getByRole("treeitem", { name: /^Page 1 \/ 2/u }).first();
      await row.focus(); await pane.page.keyboard.press("ArrowRight");
      if (variant === "keyboard") { await pane.page.keyboard.press("ArrowDown"); await pane.page.keyboard.press("Enter"); }
      else {
        const second = strip.getByRole("treeitem", { name: /^Page 2 \/ 2/u }).first();
        const rail = pane.page.locator('[data-slot="window-body"]').filter({ has: strip }).locator(':scope > [data-slot="window-engagement-overlay"]:not([data-folded="true"]) [id$=".engagement.toggle"]');
        if (await rail.isVisible()) await rail.click();
        await second.hover();
        await second.locator('[data-slot="drag-handle"][data-drag-role="transfer"]').first().dragTo(row);
      }
      await pane.page.waitForTimeout(4000);
    }
    const saved = await pane.save(`probe-${variant}.pdf`);
    await pane.page.waitForTimeout(Number(process.env.PROBE_WAIT ?? 0));
    const reopened = await pane.open(saved.path, 40_000);
    await pane.shot(`probe-${variant}-after-open`);
    const dialogs = await pane.page.locator('[role="dialog"],[role="alertdialog"]').allInnerTexts();
    console.log(JSON.stringify({ variant, reopened, dialogs }));
  } finally { await pane.context.close(); }
}
await runSteps(["plain", "keyboard", "drag"], { plain: b => probe(b, "plain"), keyboard: b => probe(b, "keyboard"), drag: b => probe(b, "drag") });

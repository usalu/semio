import type { Browser } from "playwright";
import { consoleVerdict, labels, pdfText, session, titleInFile, verdicts } from "./journey-kit.ts";

/** 🗂️ Edits an existing title through the Details tree and checks its localized rejection. */
export async function details(browser: Browser, language: "en" | "de") {
  const pane = await session(browser, language === "en" ? "en-US" : "de-DE", "details", { width: 1600, height: 600 });
  try {
    const root = pane.page.locator('[id="framework.window.sStdioWindowSnapshotDetails"]'), tree = root.locator('[data-slot="tree"]').first();
    const menu = root.locator('[id$="stdio-snapshot-details-root-add-untyped"][role="button"]');
    await menu.click();
    await root.locator('[id$="stdio-snapshot-details-root-add-0"]').click({ timeout: 10000 });
    const localized = language === "en" ? /This part of the document cannot be edited here\./u : /Dieser Teil des Dokuments kann hier nicht bearbeitet werden\./u;
    const refused = await pane.noticeWithCode("stdio.snapshot-edit.unsupported-path", localized);
    verdicts.push({ step: `${language}: a refused Details Add shows a localized announced alert`, pass: refused !== null && refused.role === "alert" && refused.live === "assertive", evidence: { refused, alerts: await pane.alerts(), notices: await pane.notices() } });
    await pane.setTitle(language, "Initial title");
    const field = root.locator('input[id$="sd-641361a1ce771173-text"]');
    for (let i = 0; i < 15 && !(await field.isVisible()); i++) { await tree.evaluate(element => element.scrollBy({ top: 180, behavior: "instant" })); await pane.page.waitForTimeout(500); }
    await field.waitFor({ state: "visible", timeout: 10000 });
    const before = await field.inputValue(), title = language === "en" ? "Details Title" : "Detailtitel";
    await field.fill(title); await field.press("Enter");
    let shown = "";
    for (const deadline = Date.now() + 20000; shown !== title && Date.now() < deadline; await pane.page.waitForTimeout(500)) shown = await pane.titleValue(language);
    const visible = await field.inputValue() === title;
    await pane.shot(`${language}-details-1-title`);
    const layer = await pane.page.getByText(`${language === "en" ? "Title" : "Titel"}: ${title}`, { exact: true }).isVisible();
    const saved = await pane.save(`${language}-details.pdf`).catch(error => ({ pressed: "failed", path: "", suggested: String(error).slice(0, 120), bytes: new Uint8Array() }));
    const inFile = titleInFile(pdfText(saved.bytes), title);
    verdicts.push({ step: `${language}: the visible Details title updates the object, text layer and saved PDF`, pass: before === "Initial title" && visible && shown === title && layer && inFile, evidence: { before, visible, shown, layer, inFile, bytes: saved.bytes.byteLength, faults: pane.faults.slice(0, 8) } });
    consoleVerdict(`${language} details`, pane, /^warning: input #\d+ insertSnapshotValue refused: dispatch-failed \(user window=s\.stdio\.window\.snapshot-details\) — stdio\.snapshot-edit\.unsupported-path$/u);
  } finally { await pane.context.close(); }
}

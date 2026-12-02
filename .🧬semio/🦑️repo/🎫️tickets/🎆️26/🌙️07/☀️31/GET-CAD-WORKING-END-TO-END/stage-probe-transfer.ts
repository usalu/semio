import { writeFile } from "node:fs/promises";
import { assert, boot, cad, join, names, noticesSeen, out, panelNames, runJourneys, session, type Browser } from "./journey-kit.ts";

/** 🔬️ Diagnoses one picked original-media transfer. */
async function journey(browser: Browser, language: "en" | "de") {
  const s = await session(browser, language), { page, step, settle } = s, c = cad(page);
  const warnings: Promise<unknown>[] = [];
  page.on("console", message => {
    if (!message.text().includes("shell.documentTransfer.import-failed")) return;
    for (const arg of message.args()) warnings.push(arg.evaluate(value => {
      const describe = (error: unknown): unknown => error instanceof Error
        ? { name: error.name, message: error.message, errors: error instanceof AggregateError ? error.errors.map(describe) : undefined }
        : String(error);
      return describe(value);
    }).catch(String));
  });
  try {
    await boot(s); await c.awaitDocumentLoaded(); await c.openPanel(panelNames[language].artifact);
    const path = join(out, "transfer-probe.obj");
    await writeFile(path, "o tetra\nv 0 0 0\nv 1 0 0\nv 0 1 0\nv 0 0 1\nf 1 3 2\nf 1 2 4\nf 1 4 3\nf 2 3 4\n");
    await step("transfer OBJ", async () => {
      const before = await c.treeCount();
      const chooser = page.waitForEvent("filechooser", { timeout: 20000 });
      await c.palette(names[language].loadRaw, "editor.loadRawRequest");
      await (await chooser).setFiles(path);
      await settle(15000);
      const notices = await noticesSeen(page), diagnostics = await Promise.all(warnings);
      await s.eventually(async () => assert.ok(await c.treeCount() > before, `OBJ did not add an object: ${JSON.stringify({ notices, diagnostics })}`), 30000);
      return { before, after: await c.treeCount(), notices, warnings: diagnostics };
    });
  } finally { await s.context.close(); }
}
await runJourneys("stage-probe-transfer", journey);

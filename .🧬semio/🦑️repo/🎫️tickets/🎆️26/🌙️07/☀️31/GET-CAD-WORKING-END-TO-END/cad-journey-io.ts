import { mkdir, writeFile } from "node:fs/promises";
import { assert, boot, cad, join, names, panelNames, out, recordNotices, noticesSeen, runJourneys, session, type Browser } from "./journey-kit.ts";

/** 📥️ Cad io journey (6020): open an example, Import CAD File (a valid OBJ adds an object, a refused file shows a notice, cancel changes nothing), export STEP; English and German.
 * Usage: `bun cad-journey-io.ts [en|de ...]`. Writes `cad-journey-io.json` under `🗑️generated/journey`.
 * @see ./journey-kit.ts */

const obj = "o tri\nv 0 0 0\nv 1000 0 0\nv 0 1000 0\nv 0 0 1000\nf 1 2 3\nf 1 2 4\nf 1 3 4\nf 2 3 4\n";

async function journey(browser: Browser, language: "en" | "de") {
  const s = await session(browser, language);
  const { page, step, eventually, settle } = s;
  const n = names[language], c = cad(page);
  const dir = join(out, "io-files"); await mkdir(dir, { recursive: true });
  const good = join(dir, "tetra.obj"), junk = join(dir, "junk.xyz");
  await writeFile(good, obj); await writeFile(junk, "not a model");
  try {
    await boot(s);
    await c.awaitDocumentLoaded(); await c.openPanel(panelNames[language].artifact);
    await recordNotices(page);
    await eventually(async () => assert.ok(await c.treeCount() > 0, "tree empty"), 30_000);
    await step("open example loads its objects", async () => {
      const before = await c.treeCount();
      await c.palette(n.setExample);
      const option = page.getByRole("option", { name: n.exampleForest, exact: true }).first();
      if (await option.count()) await option.click();
      await page.keyboard.press("Enter");
      await settle(3000);
      return { before, after: await c.treeCount() };
    });
    const importFile = async (path: string | null) => {
      const chooser = page.waitForEvent("filechooser", { timeout: 15_000 });
      await c.palette(n.importFile);
      const picker = await chooser;
      await picker.setFiles(path === null ? [] : [path]);
      await settle(2500);
    };
    await step("Import CAD File with a valid OBJ adds an object", async () => {
      const before = await c.treeCount();
      await importFile(good);
      await eventually(async () => assert.ok(await c.treeCount() > before, "no object imported"), 15_000);
      return { before, after: await c.treeCount() };
    });
    await step("Import CAD File with an unknown format shows a refusal notice", async () => {
      const before = await c.treeCount();
      await importFile(junk);
      const seen = await noticesSeen(page);
      assert.ok(Object.keys(seen).some(code => code.startsWith("cad.import.")), `no import notice ${JSON.stringify(seen)}`);
      assert.equal(await c.treeCount(), before);
      return { seen };
    });
    await step("Import CAD File cancelled changes nothing", async () => {
      const before = await c.treeCount();
      await importFile(null);
      assert.equal(await c.treeCount(), before);
      return {};
    });
    await step("export Save Current as STEP downloads a file", async () => {
      const download = page.waitForEvent("download", { timeout: 30_000 });
      await c.palette(n.saveCurrent);
      await page.keyboard.press("Enter");
      const file = await download;
      const path = join(dir, file.suggestedFilename());
      await file.saveAs(path);
      return { name: file.suggestedFilename() };
    });
  } finally { await s.context.close(); }
}
await runJourneys("cad-journey-io", journey);

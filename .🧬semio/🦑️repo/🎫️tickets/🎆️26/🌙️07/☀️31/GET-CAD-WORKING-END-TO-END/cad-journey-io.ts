import { copyFile, mkdir, writeFile } from "node:fs/promises";
import { assert, boot, cad, join, names, panelNames, out, recordNotices, noticesSeen, runJourneys, session, type Browser, type Page } from "./journey-kit.ts";

/** 📥️ Cad io journey (6020): "Import CAD File" / "CAD-Datei importieren" is the `loadRawRequest` command: it opens the file chooser and its `RequestFileOpen` effect dispatches the palette-hidden `importCadFile` {name, payload} action.
 * Covers OBJ, STEP, DWG, a refused file, an oversize file, a cancelled picker, bare Import CAD File, and Save Current as STEP, OBJ and STL; English and German.
 * Rows are clicked by `data-command-item-id` because cmdk also matches descriptions ("Save Current" highlights "Save In Play").
 * Usage: `bun cad-journey-io.ts [en|de ...]`. Writes `cad-journey-io.json` under `🗑️generated/journey`.
 * @see ./journey-kit.ts @see 📥️io/🦀️.rs `load_raw_request` */

const obj = "o tri\nv 0 0 0\nv 1000 0 0\nv 0 1000 0\nv 0 0 1000\nf 1 3 2\nf 1 2 4\nf 1 4 3\nf 2 3 4\n";
const stepFixture = process.env.CAD_STEP_FIXTURE ?? "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/6️⃣cc6/🧪️tests/🧫️fixtures/📍️cut-vertex-touching-boxes/🅰️operand-a.step";
const noticeCode = /^(cad\.(import|media)[.-]|shell\..*(size-limit|import))/u;

async function journey(browser: Browser, language: "en" | "de") {
  const s = await session(browser, language);
  const { page, eventually, settle } = s;
  const n = names[language], c = cad(page);
  const dir = join(out, "io-files"); await mkdir(dir, { recursive: true });
  const files = { obj: join(dir, "tetra.obj"), step: join(dir, "tetra.step"), dwg: join(dir, "plan.dwg"), junk: join(dir, "junk.xyz"), big: join(dir, "big.obj") };
  await writeFile(files.obj, obj); await copyFile(stepFixture, files.step); await writeFile(files.junk, "not a model");
  await writeFile(files.dwg, Buffer.concat([Buffer.from("AC1032"), Buffer.alloc(2048)]));
  await writeFile(files.big, `o big\n${"v 1 2 3\n".repeat(2_500_000)}`);
  const run = async (name: string, body: () => Promise<Record<string, unknown>>) => s.step(name, body);
  const clickRow = (query: string, id: string) => c.palette(query, id);
  const pick = async (path: string | null) => {
    const chooser = page.waitForEvent("filechooser", { timeout: 20_000 });
    await clickRow(n.loadRaw, "editor.loadRawRequest");
    await (await chooser).setFiles(path === null ? [] : [path]);
    await settle(3000);
  };
  const fresh = async () => { const seen = await noticesSeen(page); return Object.keys(seen).filter(code => noticeCode.test(code)); };
  try {
    await boot(s);
    await c.awaitDocumentLoaded(); await c.openPanel(panelNames[language].artifact);
    await recordNotices(page);
    await eventually(async () => assert.ok(await c.treeCount() > 0, "tree empty"), 30_000);
    await run("open example loads its objects", async () => {
      const before = await c.treeCount();
      await clickRow(n.setExample, "editor.setActiveExample");
      await settle(1500);
      const option = page.getByRole("option", { name: n.exampleForest, exact: true }).first();
      if (await option.count()) await option.click();
      await page.keyboard.press("Enter");
      await settle(3000);
      return { before, after: await c.treeCount() };
    });
    for (const [format, ext] of [["STEP", /\.(step|stp)$/iu], ["OBJ", /\.obj$/iu], ["STL", /\.stl$/iu]] as const) {
      await run(`${n.saveCurrent} as ${format} downloads a ${format} file`, async () => {
        const download = page.waitForEvent("download", { timeout: 30_000 });
        await clickRow(n.saveCurrent, "window-action.saveCurrent");
        await settle(1500);
        await chooseFormat(page, format);
        const file = await download;
        assert.match(file.suggestedFilename(), ext);
        const path = join(dir, `${language}-${file.suggestedFilename()}`);
        await file.saveAs(path);
        const head = (await Bun.file(path).text()).slice(0, 200);
        assert.ok(head.length > 0, "empty export");
        return { name: file.suggestedFilename(), head: head.replace(/\s+/gu, " ").slice(0, 80) };
      });
    }
    await run(`${n.exportDocument} downloads the document`, async () => {
      const download = page.waitForEvent("download", { timeout: 30_000 });
      await clickRow(n.exportDocument, "editor.exportArtifactDocument");
      const file = await download;
      return { name: file.suggestedFilename() };
    });
    await run("palette offers one Import CAD File row (the picker), not the payload-taking action", async () => {
      await page.evaluate(() => { if (document.activeElement instanceof HTMLElement) document.activeElement.blur(); document.body.focus(); });
      await page.keyboard.press(process.platform === "darwin" ? "Meta+p" : "Control+p");
      await page.locator("[role='dialog'] [data-slot='command-input']").first().waitFor({ state: "visible", timeout: 15_000 });
      await page.locator("[role='dialog'] [data-slot='command-input']").first().fill("");
      await page.keyboard.type(n.importFile);
      await settle(1500);
      const ids = await page.getByRole("option").evaluateAll(rows => rows.map(row => row.getAttribute("data-command-item-id") ?? ""));
      await page.keyboard.press("Escape");
      assert.equal(ids.filter(id => id.endsWith("importCadFile")).length, 0, `payload action offered ${JSON.stringify(ids)}`);
      assert.equal(ids.filter(id => id.endsWith("editor.loadRawRequest")).length, 1, `picker row missing ${JSON.stringify(ids)}`);
      return { ids };
    });
    for (const [kind, path] of [["OBJ", files.obj], ["STEP", files.step]] as const) {
      await run(`${n.loadRaw} with a valid ${kind} adds an object`, async () => {
        const before = await c.treeCount();
        await pick(path);
        await eventually(async () => assert.ok(await c.treeCount() > before, `no ${kind} object imported; notices ${JSON.stringify(await noticesSeen(page))}`), 20_000);
        return { before, after: await c.treeCount() };
      });
    }
    await run(`${n.loadRaw} with a DWG imports or is refused with a cad.import notice`, async () => {
      const before = await c.treeCount();
      await pick(files.dwg);
      const after = await c.treeCount();
      const codes = await fresh();
      assert.ok(after > before || codes.length > 0, "DWG neither imported nor refused");
      return { before, after, codes };
    });
    await run(`${n.loadRaw} with an unknown format shows a refusal notice`, async () => {
      const before = await c.treeCount();
      await pick(files.junk);
      const codes = await fresh();
      assert.ok(codes.some(code => /unknown-format|unreadable/u.test(code)), `no unknown-format or unreadable notice ${JSON.stringify(codes)}`);
      assert.equal(await c.treeCount(), before);
      return { codes };
    });
    await run(`${n.loadRaw} with an oversize file is refused or cancelled and changes nothing`, async () => {
      const before = await c.treeCount();
      await pick(files.big);
      await settle(6000);
      const codes = await fresh();
      assert.equal(await c.treeCount(), before, "oversize import changed the tree");
      assert.ok(codes.some(code => /oversize|capacity|size-limit/u.test(code)), `no oversize or size-limit notice ${JSON.stringify(codes)}`);
      return { codes };
    });
    await run(`${n.loadRaw} cancelled changes nothing`, async () => {
      const before = await c.treeCount();
      await pick(null);
      assert.equal(await c.treeCount(), before);
      return {};
    });
  } finally { await s.context.close(); }
}

async function chooseFormat(page: Page, format: string) {
  const trigger = page.locator("[data-slot='select-trigger']:visible").filter({ hasText: /^(STEP|OBJ|STL)$/u }).first();
  await trigger.waitFor({ state: "visible", timeout: 10_000 });
  await trigger.click();
  await page.getByRole("option", { name: format, exact: true }).first().click({ timeout: 5000 });
  await page.waitForTimeout(500);
  const execute = page.locator("[id$='action.saveCurrent.execute']:visible").first();
  await execute.waitFor({ state: "visible", timeout: 5000 });
  await execute.click({ timeout: 8000 });
}
await runJourneys("cad-journey-io", journey);

import { copyFile, mkdir, writeFile } from "node:fs/promises";
import { compareCadMeshes, inspectCadMesh, inspectCadStep } from "./cad-export-geometry.ts";
import { assert, boot, cad, join, names, panelNames, out, recordNotices, noticesSeen, root, runJourneys, session, type Browser, type Page } from "./journey-kit.ts";

/** 📥️ Cad io journey (6020): "Import CAD File" / "CAD-Datei importieren" is the `loadRawRequest` command: it opens the file chooser and its `RequestFileOpen` effect dispatches the palette-hidden `importCadFile` {name, payload} action.
 * Covers OBJ, STEP, DWG, a refused file, an oversize file, a cancelled picker, bare Import CAD File, and Save Current as STEP, OBJ and STL; English and German.
 * Rows are clicked by `data-command-item-id` because cmdk also matches descriptions ("Save Current" highlights "Save In Play").
 * Usage: `bun cad-journey-io.ts [en|de ...]`. Set `CAD_IO_SCENARIO` to `obj`, `step`, `dwg`, `unknown`, `oversize`, or `cancel` for an isolated clean-session probe.
 * @see ./journey-kit.ts @see 📥️io/🦀️.rs `load_raw_request` */

const obj = "o tri\nv 0 0 0\nv 1000 0 0\nv 0 1000 0\nv 0 0 1000\nf 1 3 2\nf 1 2 4\nf 1 4 3\nf 2 3 4\n";
const stepFixture = process.env.CAD_STEP_FIXTURE ?? join(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🏅️standards/🔖️ap214/🪆️subsets/6️⃣cc6/🧪️tests/🧫️fixtures/📍️cut-vertex-touching-boxes/🅰️operand-a.step");
const noticeCode = /^(cad\.(import|media)[.-]|shell\..*(size-limit|import))/u;
const scenario = process.env.CAD_IO_SCENARIO;
if (scenario && !["positive", "obj", "step", "dwg", "unknown", "oversize", "cancel"].includes(scenario)) throw new Error(`Unknown CAD_IO_SCENARIO: ${scenario}`);

const importsGeometry = (kind: "obj" | "step") => !scenario || scenario === "positive" || scenario === kind;

async function journey(browser: Browser, language: "en" | "de") {
  const s = await session(browser, language);
  const { page, eventually, settle } = s;
  const n = names[language], c = cad(page);
  const dir = join(out, "io-files"); await mkdir(dir, { recursive: true });
  const files = { obj: join(dir, "tetra.obj"), step: join(dir, "tetra.step"), dwg: join(dir, "plan.dwg"), junk: join(dir, "junk.xyz"), big: join(dir, "big.obj") };
  if (importsGeometry("obj")) await writeFile(files.obj, obj);
  if (importsGeometry("step")) await copyFile(stepFixture, files.step);
  if (!scenario || scenario === "unknown") await writeFile(files.junk, "not a model");
  if (!scenario || scenario === "dwg") await writeFile(files.dwg, Buffer.concat([Buffer.from("AC1032"), Buffer.alloc(2048)]));
  if (!scenario || scenario === "oversize") await writeFile(files.big, `o big\n${"v 1 2 3\n".repeat(2_500_000)}`);
  const run = async (name: string, body: () => Promise<Record<string, unknown>>) => s.step(name, body);
  const clickRow = (query: string, id: string) => c.palette(query, id);
  const sceneInstances = async (before?: ReadonlySet<string>) => (await Promise.all(n.windows.map(async (name, pane) => {
    const world = c.window(name).locator("[data-instances-json]").first();
    const previous = before ? [...before].filter(id => id.startsWith(`${pane}:`)) : null;
    return world.evaluate((element, { paneIndex, previous }) => {
      const instances: { id: string; meshId?: string }[] = JSON.parse(element.getAttribute("data-instances-json") ?? "[]");
      const rows = instances.filter(instance => instance.meshId).map(instance => ({ id: `${paneIndex}:${instance.id}`, meshId: instance.meshId! }));
      const prior = new Set(previous);
      const added = previous === null ? [] : rows.filter(row => !prior.has(row.id));
      const meshes: { id: string; data?: { positions: number[]; indices: number[] } }[] = added.length === 0 ? [] : JSON.parse(element.getAttribute("data-meshes-json") ?? "[]");
      const byId = new Map(meshes.map(mesh => [mesh.id, mesh.data]));
      return rows.map(row => {
        const mesh = prior.has(row.id) ? undefined : byId.get(row.meshId);
        const positions = Array.isArray(mesh?.positions) ? mesh.positions : [];
        const indices = Array.isArray(mesh?.indices) ? mesh.indices : [];
        const vertices = positions.length / 3;
        const triangles = indices.length / 3;
        const valid = Number.isInteger(vertices) && vertices >= 3 && Number.isInteger(triangles) && triangles >= 1
          && positions.every(Number.isFinite)
          && indices.every(index => Number.isInteger(index) && index >= 0 && index < vertices);
        return { ...row, vertices, triangles, valid, geometry: valid ? JSON.stringify([positions, indices]) : undefined };
      });
    }, { paneIndex: pane, previous }, { timeout: 5000 });
  }))).flat().sort((left, right) => left.id.localeCompare(right.id));
  const pick = async (path: string | null) => {
    const chooser = page.waitForEvent("filechooser", { timeout: 20_000 });
    await clickRow(n.loadRaw, "editor.loadRawRequest");
    const selected = await chooser;
    if (path === null) {
      const input = selected.element();
      assert.deepEqual(await input.evaluate(element => {
        if (!(element instanceof HTMLInputElement)) throw new Error("file chooser did not expose its input");
        element.dispatchEvent(new Event("cancel"));
        return { change: element.onchange === null, cancel: element.oncancel === null };
      }), { change: true, cancel: true }, "cancel did not settle the shell picker");
    } else await selected.setFiles([path]);
    await settle(3000);
  };
  const resetNotices = async () => {
    for (const button of await page.locator("[data-notice-code] button:visible").all()) await button.click();
    await eventually(async () => assert.equal(await page.locator('[data-notice-code^="cad.import."], [data-notice-code^="shell.documentTransfer."]').count(), 0), 10_000);
    await page.evaluate(() => { const seen = (window as unknown as { __notices?: Record<string, string> }).__notices; if (seen) for (const code of Object.keys(seen)) delete seen[code]; });
  };
  const fresh = async () => { const seen = await noticesSeen(page); return Object.keys(seen).filter(code => noticeCode.test(code)); };
  const refusal = async (file: string, explanation: string, faultStart: number) => {
    const expected = language === "en" ? `“${file}” could not be opened as a document.` : `„${file}“ konnte nicht als Dokument geöffnet werden.`;
    assert.ok((await noticesSeen(page))["shell.documentTransfer.import-failed"]?.includes(expected), `missing localized refusal for ${file}`);
    const index = s.faults.findIndex((line, i) => i >= faultStart && line.includes("shell.documentTransfer.import-failed") && line.includes(explanation));
    assert.ok(index >= 0, `missing CAD refusal: ${explanation}`);
    return index;
  };
  try {
    await boot(s);
    await c.awaitDocumentLoaded(); await c.openPanel(panelNames[language].artifact);
    await recordNotices(page);
    await eventually(async () => assert.ok(await c.treeCount() > 0, "tree empty"), 30_000);
    if (!scenario) {
    await run("open example replaces the current objects", async () => {
      const before = await c.stableCount();
      await c.palette(n.addObject);
      await eventually(async () => assert.equal(await c.treeCount(), before + 1), 15_000);
      await clickRow(n.setExample, "editor.setActiveExample");
      await page.locator('[id$=".setActiveExample.arg.exampleId.input"]:visible').click({ timeout: 15_000 });
      await page.getByRole("option", { name: n.exampleForest, exact: true }).click();
      await page.locator('[id$=".setActiveExample-execute"]:visible').click({ timeout: 15_000 });
      await c.openPanel(panelNames[language].artifact);
      await eventually(async () => assert.equal(await c.treeCount(), before), 90_000);
      return { before, edited: before + 1, reloaded: await c.treeCount() };
    });
    let objWitness: ReturnType<typeof inspectCadMesh> | undefined;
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
        const bytes = new Uint8Array(await Bun.file(path).arrayBuffer());
        if (format === "STEP") return { name: file.suggestedFilename(), bytes: bytes.length, geometry: inspectCadStep(bytes) };
        const geometry = inspectCadMesh(format, bytes);
        if (format === "OBJ") objWitness = geometry;
        else { assert.ok(objWitness, "OBJ export witness is missing"); compareCadMeshes(objWitness, geometry); }
        return { name: file.suggestedFilename(), bytes: bytes.length, geometry };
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
    }
    for (const kind of ["obj", "step"] as const) {
      if (!importsGeometry(kind)) continue;
      const format = kind.toUpperCase();
      await run(`${n.loadRaw} with a valid ${format} adds an undoable object`, async () => {
        await resetNotices();
        const faultStart = s.faults.length;
        const before = new Set((await sceneInstances()).map(instance => instance.id));
        await pick(files[kind]);
        let after: Awaited<ReturnType<typeof sceneInstances>> = [];
        await eventually(async () => {
          after = await sceneInstances(before);
          const added = after.filter(instance => !before.has(instance.id));
          assert.equal(added.length, 1, `expected one ${format} instance; notices ${JSON.stringify(await noticesSeen(page))}`);
          const [imported] = added;
          assert.ok(imported?.valid, `missing or invalid ${format} import tessellation: ${JSON.stringify(added)}`);
          if (kind === "obj") assert.equal(imported.triangles, 4, "the tetrahedron retains its four faces");
          if (kind === "step" && !process.env.CAD_STEP_FIXTURE) assert.ok(imported.triangles >= 12, "the STEP box tessellates six planar faces");
          assert.deepEqual(after.map(instance => instance.id).filter(id => before.has(id)), [...before], "import removed a pre-existing instance");
        }, 20_000);
        await c.palette(n.undo);
        await eventually(async () => {
          assert.deepEqual((await sceneInstances()).map(instance => instance.id), [...before], `undo did not remove the ${format} import`);
        }, 20_000);
        await c.palette(n.redo);
        await eventually(async () => {
          assert.deepEqual(await sceneInstances(before), after, `redo did not restore the ${format} import and its exact tessellation`);
        }, 20_000);
        await settle(3000);
        assert.ok(!(await fresh()).includes("shell.documentTransfer.import-failed"), `${format} published but reported a refusal`);
        assert.ok(!s.faults.slice(faultStart).some(line => line.includes("shell.documentTransfer.import-failed")), `${format} published but logged a refusal`);
        const meshes = after.filter(instance => !before.has(instance.id)).map(({ id, meshId, vertices, triangles }) => ({ id, meshId, vertices, triangles }));
        return { before: before.size, after: after.length, added: meshes.map(mesh => mesh.id), meshes, undoRedo: true };
      });
    }
    if (!scenario || scenario === "dwg") await run(`${n.loadRaw} with a DWG imports or is refused`, async () => {
      const before = await c.treeCount();
      await resetNotices();
      const faultStart = s.faults.length;
      await pick(files.dwg);
      const explanation = "the file cannot be read as dwg";
      await eventually(async () => { if (await c.treeCount() <= before) await refusal("plan.dwg", explanation, faultStart); }, 20_000);
      const after = await c.treeCount(), codes = await fresh();
      if (after === before) {
        s.faults.splice(await refusal("plan.dwg", explanation, faultStart), 1);
        await resetNotices(); await pick(null);
        assert.equal(await c.treeCount(), before);
        assert.deepEqual(await fresh(), [], "reopening after refusal produced a notice");
      }
      return { before, after, codes };
    });
    if (!scenario || scenario === "unknown") await run(`${n.loadRaw} with an unknown format shows a refusal notice`, async () => {
      const before = await c.treeCount();
      await resetNotices();
      const faultStart = s.faults.length;
      await pick(files.junk);
      const explanation = "the file is not a STEP, OBJ, STL, GLB, DWG or spatial scene JSON file";
      await eventually(async () => { await refusal("junk.xyz", explanation, faultStart); }, 20_000);
      const codes = await fresh();
      assert.equal(await c.treeCount(), before);
      s.faults.splice(await refusal("junk.xyz", explanation, faultStart), 1);
      await resetNotices();
      await pick(null);
      assert.equal(await c.treeCount(), before);
      assert.deepEqual(await fresh(), [], "reopening after refusal produced a notice");
      return { codes, explanation, reopened: true };
    });
    if (!scenario || scenario === "oversize") await run(`${n.loadRaw} with an oversize file is refused or cancelled and changes nothing`, async () => {
      const before = await c.treeCount();
      await resetNotices();
      await pick(files.big);
      await eventually(async () => assert.ok((await fresh()).includes("shell.documentTransfer.import-size-limit"), `no size-limit notice ${JSON.stringify(await fresh())}`), 20_000);
      const codes = await fresh();
      const notices = await noticesSeen(page);
      assert.ok(notices["shell.documentTransfer.import-size-limit"]?.includes("big.obj"), "size-limit notice names a different file");
      assert.equal(await c.treeCount(), before, "oversize import changed the tree");
      return { codes };
    });
    if (!scenario || scenario === "cancel") await run(`${n.loadRaw} cancelled changes nothing`, async () => {
      const before = await c.treeCount();
      await resetNotices();
      await pick(null);
      assert.equal(await c.treeCount(), before);
      assert.deepEqual(await fresh(), [], "cancel produced an import refusal");
      await pick(null);
      assert.equal(await c.treeCount(), before);
      assert.deepEqual(await fresh(), [], "reopening after cancel produced an import refusal");
      return { reopened: true };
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
await runJourneys(scenario ? `cad-journey-io-${scenario}` : "cad-journey-io", journey);

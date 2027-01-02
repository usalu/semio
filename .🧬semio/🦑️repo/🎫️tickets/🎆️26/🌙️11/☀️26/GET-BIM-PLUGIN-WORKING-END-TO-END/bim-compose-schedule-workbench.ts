import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

const root = import.meta.dirname, generated = join(root, "🗑️generated");
const source = join(generated, "bim-schedule-acceptance-stage");
const output = join(generated, "bim-schedule-acceptance-viewport-persistence-stage");
const sha = (bytes: Uint8Array | string) => Bun.SHA256.hash(bytes, "hex");
const expected = {
  baseline: "6c3c527dc11c22fd39ad0c5e3926d211b82dae2303c8beaaa5cdb98db7e2e2d2",
  previousBaseline: "72fd72e83e9dfdf2fe6c2333e515ae74a5d93c6acabe527fbe34bbde247d9442",
  previousSchedule: "3a3a8fd9bc016c788a7cfbd38134dd3d2aa521491d6776ca879413761db0053d",
  mounted: "d8da0303ed9e2ffa522d5e6f9de1f49d3588b5d327badf2042a7f72e13a65ca1",
  combined: "6b41105868c0a411ed6a9679b50e5115d0b239cc27b4be4a360c8187a02852bd",
};
const insertion = 'import { activeImportWorkbenchV1 } from "./bim-import-active-workbench.ts";\n';
const call = '      const taskId = await task.getAttribute("data-semio-task-manager-task");\n      if (!taskId) throw Error("The large IFC import task identity disappeared");\n      await activeImportWorkbenchV1(driver.page, taskId, context.waits * 5000);\n';
const oldClose = "const closeWindow = async (driver: Driver, window: Window) => {\n  const close = driver.tab(window).locator(\"xpath=..\").getByRole(\"button\", { name: /close|schliessen|schließen/iu }).first();\n  if (await driver.visible(close)) await driver.click(close);\n  await driver.settle();\n};";
const newClose = "export const closeWindow = async (driver: Driver, window: Window) => {\n  const tab = driver.tab(window), surface = driver.surface(window);\n  await tab.waitFor({ state: \"visible\", timeout: 30000 });\n  const close = tab.locator(\"xpath=..\").getByRole(\"button\", { name: /close|schliessen|schließen/iu }).first();\n  await close.waitFor({ state: \"visible\", timeout: 30000 });\n  await driver.click(close);\n  await tab.waitFor({ state: \"detached\", timeout: 30000 });\n  await surface.waitFor({ state: \"detached\", timeout: 30000 });\n};";
const oldSheetType = "type SheetModel = { views: Record<string, { name: string; kind: string; storey?: string }>; sheets: Record<string, unknown>; viewports: Record<string, { sheet: string; view: string }>; walls: Record<string, unknown> };";
const newSheetType = "type SheetModel = { views: Record<string, { name: string; kind: string; storey?: string }>; sheets: Record<string, unknown>; viewports: Record<string, { sheet: string; view: string; position: { x: number; y: number }; scale: number; crop?: { min: { x: number; y: number }; max: { x: number; y: number } } | null }>; walls: Record<string, unknown> };";
const viewportGuard = "  if (!viewport.position || !Number.isFinite(viewport.position.x) || !Number.isFinite(viewport.position.y) || !Number.isSafeInteger(viewport.scale) || viewport.scale < 1 || viewport.scale > 1000 || !isDeepStrictEqual(reopened.viewports[id]?.position, viewport.position) || reopened.viewports[id]?.scale !== viewport.scale || !isDeepStrictEqual(reopened.viewports[id]?.crop ?? null, viewport.crop ?? null)) throw Error(\"Reopened sheet lost viewport placement, scale or crop\");\n";
const viewportReturn = "  return { sheetId: sheets[0]!, viewId, viewportId: id };";
const once = (text: string, from: string, to: string) => {
  assert.equal(text.split(from).length, 2, "Expected one exact schedule composition seam");
  return text.replace(from, to);
};

/** 🧩 Reproduces the Schedule Place overlay with the exact current Workbench acceptance additions. */
export async function composeScheduleWorkbenchSuiteV1() {
  const [base, prior, mounted] = await Promise.all([
    readFile(join(root, "bim-acceptance-gaps.ts"), "utf8"),
    readFile(join(source, "bim-acceptance-gaps.ts"), "utf8"),
    readFile(join(source, "bim-schedule-place-mounted.ts")),
  ]);
  assert.equal(sha(base), expected.baseline);
  assert.equal(sha(once(once(once(once(once(base, viewportGuard, ""), newSheetType, oldSheetType), newClose, oldClose), insertion, ""), call, "")), expected.previousBaseline);
  assert.equal(sha(prior), expected.previousSchedule);
  assert.equal(sha(mounted), expected.mounted);
  const importSeam = 'import { assertUnchangedElements, keyboardCancel, observeImportProgressV1 } from "./cancel-durability.mjs";\n';
  const taskSeam = "      let task = await begin();\n";
  const combined = once(once(once(once(once(prior, importSeam, importSeam + insertion), taskSeam, taskSeam + call), oldClose, newClose), oldSheetType, newSheetType), viewportReturn, viewportGuard + viewportReturn);
  assert.equal(sha(combined), expected.combined);
  assert.equal(sha(once(once(once(once(once(combined, viewportGuard, ""), newSheetType, oldSheetType), newClose, oldClose), insertion, ""), call, "")), expected.previousSchedule);
  await mkdir(output, { recursive: true });
  for (const [name, bytes, pin] of [
    ["bim-acceptance-gaps.ts", Buffer.from(combined), expected.combined],
    ["bim-schedule-place-mounted.ts", mounted, expected.mounted],
  ] as const) {
    const path = join(output, name);
    try { await writeFile(path, bytes, { flag: "wx" }); }
    catch (error) {
      if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
      assert.equal(sha(await readFile(path)), pin, "Existing schedule composition changed");
    }
  }
  return { output, baseline: expected.baseline, previousSchedule: expected.previousSchedule, combined: expected.combined, mounted: expected.mounted };
}

if (import.meta.main) console.log(JSON.stringify(await composeScheduleWorkbenchSuiteV1()));

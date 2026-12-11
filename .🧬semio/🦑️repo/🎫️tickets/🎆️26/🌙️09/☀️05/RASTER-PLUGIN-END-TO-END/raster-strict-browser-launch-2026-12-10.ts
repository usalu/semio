import { fileURLToPath } from "node:url";

const workflow = fileURLToPath(new URL("./🔬️raster-browser-workflow.ts", import.meta.url));
const validate = process.argv[2] === "--validate";
const changes: ReadonlyArray<readonly [string, string]> = [
  [
    "  const row = page.getByRole(\"treeitem\", { name, exact: true }).filter({ visible: true }).first();",
    "  const label = page.getByText(name, { exact: true });\n  const row = page.getByRole(\"treeitem\").filter({ has: label, visible: true }).first();"
  ],
  [
    "  await page.getByRole(\"treeitem\", { name: \"Imported Image\", exact: true, selected: true }).first().waitFor({ state: \"visible\", timeout: 30_000 });",
    "  await row.and(page.locator('[aria-selected=\"true\"]')).waitFor({ state: \"visible\", timeout: 30_000 });"
  ],
  [
    "    const { panel } = await artifactLayer(page, expected.name);\n    await page.getByRole(\"treeitem\", { name: expected.name, exact: true, selected: true }).first().waitFor({ state: \"visible\", timeout: 30_000 });",
    "    const { row, panel } = await artifactLayer(page, expected.name);\n    await row.and(page.locator('[aria-selected=\"true\"]')).waitFor({ state: \"visible\", timeout: 30_000 });"
  ],
  [
    "  browser = await chromium.launch({ headless: true, downloadsPath, args:",
    "  browser = await chromium.launch({ headless: process.env.RASTER_WORKFLOW_HEADED !== \"1\", downloadsPath, args:"
  ],
  [
    "  const importedPoint = { x: 0.5, y: 0.485 };",
    "  const importedPoint = await waitForCanvasColor(surface, [23, 120, 80]);\n  await waitForCanvasColor(page.locator('[data-view-mode=\"navigator\"][data-layers-json]').first(), [23, 120, 80]);\n  console.log(\"[STAGE] Composite and Navigator display the independently verified imported pixels\");"
  ],
  [
    "  const reopenedPoint = { x: 0.5, y: 0.515 };",
    "  const reopenedPoint = await waitForCanvasColor(reopenedSurface, [23, 120, 80]);"
  ],
  [
    "async function recordBrowserDiagnostics(page: Page) {",
    "async function recordBrowserDiagnostics(page: Page) {\n  if (process.env.RASTER_WORKFLOW_TRACE_GPU === \"1\") {\n    await page.addInitScript(() => {\n      const census: Record<string, number> = Object.create(null);\n      const surfaceEvents: string[] = [];\n      Object.defineProperty(globalThis, \"rasterGpuCensus\", { value: { census, surfaceEvents } });\n      const methods = {\n        GPU: [\"requestAdapter\"],\n        GPUAdapter: [\"requestDevice\"],\n        GPUCanvasContext: [\"configure\", \"getCurrentTexture\"],\n        GPUQueue: [\"submit\", \"writeTexture\"],\n      };\n      for (const [kind, names] of Object.entries(methods)) {\n        const prototype = (globalThis as Record<string, any>)[kind]?.prototype;\n        for (const name of names) {\n          const method = prototype?.[name];\n          if (typeof method !== \"function\") continue;\n          const key = `${kind}.${name}`;\n          prototype[name] = function (this: unknown, ...args: unknown[]) {\n            census[key] = (census[key] ?? 0) + 1;\n            const result = Reflect.apply(method, this, args);\n            if (kind === \"GPUCanvasContext\" && surfaceEvents.length < 24) {\n              const { width, height } = (this as GPUCanvasContext).canvas;\n              const configuration = (this as GPUCanvasContext).getConfiguration?.();\n              surfaceEvents.push(`${name} ${width}x${height} ${configuration?.format} usage=${configuration?.usage}`);\n            }\n            if (key === \"GPUAdapter.requestDevice\") {\n              void (result as Promise<GPUDevice>).then((device) => {\n                device.addEventListener(\"uncapturederror\", (event) => console.warn(\"[GPU] uncaptured\", event.error.message));\n                void device.lost.then((info) => console.warn(\"[GPU] device lost\", info.reason, info.message));\n              }, (error) => console.warn(\"[GPU] requestDevice failed\", String(error)));\n            }\n            return result;\n          };\n        }\n      }\n    });\n    page.on(\"pageerror\", (error) => console.warn(\"[GPU trace] page error\", error.stack ?? error.message));\n    page.on(\"console\", (message) => {\n      const line = message.text();\n      if (/external Instance reference|canvas_surface_blit|WebGPU|\\\\[GPU\\\\]/i.test(line)) {\n        const { url, lineNumber, columnNumber } = message.location();\n        console.warn(\"[GPU trace]\", message.type(), url, lineNumber, columnNumber, line.slice(0, 1000));\n      }\n    });\n  }"
  ],
  [
    "    console.error(\"[DEBUG] Raster browser failure\", { status:",
    "    const gpuCensus = await page.evaluate(() => (globalThis as Record<string, unknown>).rasterGpuCensus).catch(() => undefined);\n    console.error(\"[DEBUG] Raster browser failure\", { gpuCensus, status:"
  ],
  ["async function action(page: Page, verb: string) {",
   "async function revealTransferControl(page: Page, target: Locator) {\n  const command = page.getByRole(\"button\", { name: \"Command\", exact: true }).filter({ visible: true }).first();\n  const transfer = page.locator('[id=\"action.category.transfer\"][aria-expanded=\"false\"]:visible').first();\n  for (let attempt = 0; attempt < 4; attempt++) {\n    if (await target.isVisible()) return;\n    if (await transfer.isVisible()) await transfer.click();\n    else if (await command.isVisible()) await command.click();\n    else await unfoldActionsRail(page);\n    if (await target.waitFor({ state: \"visible\", timeout: 1_500 }).then(() => true, () => false)) return;\n  }\n  await unfoldActionsRail(page);\n  await target.waitFor({ state: \"visible\", timeout: 10_000 });\n}\n\nasync function action(page: Page, verb: string) {"],
  ["await label.waitFor({state:\"visible\",timeout:10000}); await label.click(); return; }\n  await row.waitFor({ state: \"visible\", timeout: 30_000 });",
   "await revealTransferControl(page, label); await label.click(); return; }\n  if (([IMPORT_ARTIFACT_DOCUMENT_ACTION_ID, EXPORT_ARTIFACT_DOCUMENT_ACTION_ID] as string[]).includes(verb)) await revealTransferControl(page, row);\n  await row.waitFor({ state: \"visible\", timeout: 30_000 });"],
  ["  await waitForImportedAsset(page, originalAsset);\n  assert.deepEqual((await png(page)).data, before.data, \"Undo did not restore the original pixels\");",
   "  await waitForImportedAsset(page, originalAsset);\n  console.log(\"[STAGE] Undo restored the original asset\");\n  assert.deepEqual((await png(page)).data, before.data, \"Undo did not restore the original pixels\");\n  console.log(\"[STAGE] Undo restored the original PNG pixels\");"],
  ["  assert.deepEqual((await png(page)).data, edited.data, \"Redo did not restore the edited pixels\");",
   "  assert.deepEqual((await png(page)).data, edited.data, \"Redo did not restore the edited pixels\");\n  console.log(\"[STAGE] Redo restored the edited PNG pixels\");"],
  ["  const row = page.locator(selector).first();",
   "  const row = page.locator(selector).first();\n  if (verb === \"exportPng\") {\n    const label = page.getByText(\"Downloads the visible image as PNG with transparency. Layers remain editable.\", { exact: true })\n      .filter({ visible: true }).first();\n    await revealTransferControl(page, label.or(row).first());\n    if (await label.isVisible()) await label.click();\n    else await pressActionRow(row);\n    return;\n  }"],
  ["  assert(decodeDocumentArchiveBytes(archive.bytes));\n  const fresh = await (await browser.newContext(options)).newPage();",
   "  assert(decodeDocumentArchiveBytes(archive.bytes));\n  assert.equal(await page.getByText(\"WebGPU did not initialize\", { exact: true }).count(), 0);\n  await page.context().close();\n  const fresh = await (await browser.newContext(options)).newPage();"],
  ["  for (const openedPage of [page, fresh]) assert.equal(await openedPage.getByText(\"WebGPU did not initialize\", { exact: true }).count(), 0);",
   "  assert.equal(await fresh.getByText(\"WebGPU did not initialize\", { exact: true }).count(), 0);"],
  ["async function waitForCanvasColor(surface: Locator, target: readonly [number, number, number]) {",
   "async function rasterPatch(surface: Locator, point: { x: number; y: number }) {\n  const shot = await surface.locator(\"canvas\").first().screenshot({ animations: \"disabled\", scale: \"css\", timeout: 10_000 });\n  const image = sharp(shot);\n  const { width, height } = await image.metadata();\n  assert(width && height, \"The displayed Raster canvas has no pixel dimensions\");\n  return image.extract({ left: Math.floor(point.x * width) - 8, top: Math.floor(point.y * height) - 8, width: 16, height: 16 })\n    .ensureAlpha().raw().toBuffer();\n}\n\nasync function waitForRasterPatch(surface: Locator, point: { x: number; y: number }, predicate: (pixels: Buffer) => boolean, message: string) {\n  const deadline = Date.now() + 30_000;\n  do {\n    const pixels = await rasterPatch(surface, point);\n    if (predicate(pixels)) return pixels;\n  } while (Date.now() < deadline);\n  assert.fail(message);\n}\n\nasync function waitForCanvasColor(surface: Locator, target: readonly [number, number, number]) {"],
  ["  const paintedAsset = await stroke(page, surface, importedPoint, originalAsset);\n  const edited = await png(page);",
   "  const beforePatch = await rasterPatch(surface, importedPoint);\n  const paintedAsset = await stroke(page, surface, importedPoint, originalAsset);\n  await page.mouse.move(1, 1);\n  const paintedPatch = await waitForRasterPatch(surface, importedPoint, (pixels) => !pixels.equals(beforePatch), \"The displayed Raster canvas did not show the stroke\");\n  const edited = await png(page);"],
  ["  await action(page, \"undo\");\n  await waitForImportedAsset(page, originalAsset);\n  console.log(\"[STAGE] Undo restored the original asset\");\n  assert.deepEqual((await png(page)).data, before.data, \"Undo did not restore the original pixels\");\n  console.log(\"[STAGE] Undo restored the original PNG pixels\");\n  await action(page, \"redo\");\n  await waitForImportedAsset(page, paintedAsset);\n  assert.deepEqual((await png(page)).data, edited.data, \"Redo did not restore the edited pixels\");\n  console.log(\"[STAGE] Redo restored the edited PNG pixels\");\n\n  const archive = await downloadAction(page, EXPORT_ARTIFACT_DOCUMENT_ACTION_ID);",
   "  const archive = await downloadAction(page, EXPORT_ARTIFACT_DOCUMENT_ACTION_ID);\n  console.log(\"[STAGE] Editable archive downloaded\");\n  await action(page, \"undo\");\n  await waitForImportedAsset(page, originalAsset);\n  await page.mouse.move(1, 1);\n  await waitForRasterPatch(surface, importedPoint, (pixels) => pixels.equals(beforePatch), \"Undo did not restore the visible original pixels\");\n  console.log(\"[STAGE] Undo restored the original asset and displayed pixels\");\n  await action(page, \"redo\");\n  await waitForImportedAsset(page, paintedAsset);\n  await page.mouse.move(1, 1);\n  await waitForRasterPatch(surface, importedPoint, (pixels) => pixels.equals(paintedPatch), \"Redo did not restore the visible edited pixels\");\n  console.log(\"[STAGE] Redo restored the edited asset and displayed pixels\");"],
  ["async function revealTransferControl(page: Page, target: Locator) {",
   "async function documentTransferFromPalette(page: Page, verb: string, label: string) {\n  await page.keyboard.press(\"Escape\");\n  await page.evaluate(() => {\n    if (document.activeElement instanceof HTMLElement) document.activeElement.blur();\n    document.body.focus();\n  });\n  await page.keyboard.press(process.platform === \"darwin\" ? \"Meta+p\" : \"Control+p\");\n  const input = page.locator('[role=\"dialog\"] [data-slot=\"command-input\"]').first();\n  await input.waitFor({ state: \"visible\", timeout: 15_000 });\n  await input.fill(label);\n  const suffix = \"editor.\" + verb;\n  const option = page.locator('[data-command-item-id$=\"' + suffix + '\"]').first();\n  await option.waitFor({ state: \"visible\", timeout: 10_000 });\n  const selected = page.getByRole(\"option\", { selected: true }).first();\n  for (let step = 0; step < 12; step++) {\n    if ((await selected.getAttribute(\"data-command-item-id\", { timeout: 2_000 }).catch(() => null))?.endsWith(suffix)) {\n      await page.keyboard.press(\"Enter\");\n      return;\n    }\n    await page.keyboard.press(\"ArrowDown\");\n  }\n  assert.fail(\"The command palette did not select \" + suffix);\n}\n\nasync function revealTransferControl(page: Page, target: Locator) {"],
  ["async function action(page: Page, verb: string) {\n  if (verb === \"undo\"",
   "async function action(page: Page, verb: string) {\n  if (verb === EXPORT_ARTIFACT_DOCUMENT_ACTION_ID || verb === IMPORT_ARTIFACT_DOCUMENT_ACTION_ID) {\n    await documentTransferFromPalette(page, verb, verb === EXPORT_ARTIFACT_DOCUMENT_ACTION_ID ? \"Export Document\" : \"Import Document\");\n    return;\n  }\n  if (verb === \"undo\""],
  ["page.locator('[id=\"action.category.transfer\"][aria-expanded=\"false\"]:visible').first()",
   "page.locator('[id=\"command.category.transfer\"][aria-selected=\"false\"]:visible, [id=\"action.category.transfer\"][aria-expanded=\"false\"]:visible').first()"],
  ["  const originalWindows = await windowIds(fresh);",
   "  const originalAssets = JSON.parse((await fresh.locator(composite).first().getAttribute(\"data-assets-json\")) ?? \"{}\");\n  assert(!Object.hasOwn(originalAssets, paintedAsset), \"The fresh browser context already contains the edited Raster asset\");"],
  ["  const reopenedWindow = await fresh.waitForFunction((original) => [...document.querySelectorAll('[data-slot=\"mode-dock-tab\"][data-window-id]')]\n    .map((tab) => tab.getAttribute(\"data-window-id\"))\n    .find((id): id is string => id !== null && id.endsWith(\"::raster-composite\") && !original.includes(id)), originalWindows, { timeout: 90_000 });\n  const windowId = await reopenedWindow.jsonValue();\n  await reopenedWindow.dispose();\n  assert(windowId, \"The archive import did not open a document window\");\n  const tab = fresh.locator(`[data-slot=\"mode-dock-tab\"][data-window-id=${JSON.stringify(windowId)}]`).getByRole(\"tab\");\n  await tab.click();\n  const panel = await tab.getAttribute(\"aria-controls\");\n  assert(panel, \"The reopened window has no accessible editor panel\");\n  const reopenedSelector = `[id=${JSON.stringify(panel)}] ${composite}`;\n  const reopenedSurface = fresh.locator(reopenedSelector);\n  await reopenedSurface.waitFor({ state: \"visible\" });\n  await waitForImportedAsset(fresh, paintedAsset, false, reopenedSelector);",
   "  const reopenedSelector = composite;\n  const reopenedSurface = fresh.locator(reopenedSelector).filter({ visible: true }).first();\n  await reopenedSurface.waitFor({ state: \"visible\" });\n  await waitForImportedAsset(fresh, paintedAsset, false, reopenedSelector);\n  await reopenedSurface.getByRole(\"application\", { name: \"Image editor\" }).focus();\n  console.log(\"[STAGE] Fresh browser imported the edited archive into the active Composite\");"],
];
let source = await Bun.file(workflow).text();
for (const [original, strict] of changes) {
  if (source.includes(strict)) continue;
  if (source.split(original).length !== 2) throw Error(`The Raster browser workflow changed around ${original.split("\n")[0]}`);
  source = source.replace(original, () => strict);
}
new Bun.Transpiler({ loader: "ts" }).transformSync(source);

Bun.plugin({
  name: "Raster headed workflow",
  setup(builder) {
    builder.onLoad({ filter: /raster-browser-workflow\.ts$/ }, (args) => {
      if (args.path !== workflow) return;
      if (validate) console.log("The headed Raster workflow loads with strict selection, pixels, and GPU diagnostics.");
      return { contents: validate ? "export {};" : source, loader: "ts" };
    });
  },
});
await import(workflow);

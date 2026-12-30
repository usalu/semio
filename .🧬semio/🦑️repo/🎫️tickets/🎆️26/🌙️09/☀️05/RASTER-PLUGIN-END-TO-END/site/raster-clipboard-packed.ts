//! 🧪️ Runs only the clipboard gate on a supplied packed Pages folder.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { plugin } from "bun";
const target = join(import.meta.dir, "raster-release-browser.ts");
let source = await readFile(target, "utf8");
const replaceOnce = (anchor: string, value: string) => { assert.equal(source.split(anchor).length, 2, `Packed gate anchor changed: ${anchor}`); source = source.replace(anchor, value); };
replaceOnce('import assert from "node:assert/strict";', 'import assert from "node:assert/strict";\nimport { installRasterMemoryClipboardV1, verifyRasterClipboardV1 } from "./raster-clipboard-gate.ts";');
replaceOnce('  const context = await browser.newContext({ locale, viewport: { width: 1600, height: 1050 }, acceptDownloads: true });', '  const context = await browser.newContext({ locale, viewport: { width: 1600, height: 1050 }, acceptDownloads: true });\n  await context.addInitScript(installRasterMemoryClipboardV1);\n  if (process.env.RASTER_CLIPBOARD_TRACE === "1") await (await import("./raster-clipboard-action-trace.ts")).installPackedClipboardTraceV1(context);\n  if (process.env.RASTER_CLIPBOARD_KEY_TRACE === "1") await (await import("./raster-clipboard-key-trace.ts")).installPackedClipboardKeyTraceV1(context);');
replaceOnce('      { name: "Rectangle selection and history", run: page => verifyRasterSelection(page, drawing) },', '      { name: "Rectangle selection and history", run: page => verifyRasterSelection(page, drawing) },\n      { name: "Isolated clipboard and history", run: page => verifyRasterClipboardV1(page, drawing) },');
new Bun.Transpiler({ loader: "ts" }).transformSync(source);
new Bun.Transpiler({ loader: "ts" }).transformSync(await readFile(join(import.meta.dir, "raster-clipboard-gate.ts"), "utf8"));
if (process.argv.includes("--check")) { console.log("Packed clipboard hooks and syntax verified; no browser launched."); process.exit(0); }
const folder = process.argv[2]; assert.ok(folder && !folder.startsWith("--"), "Pass the exact packed Pages folder after the active gate releases its browser");
await plugin({ name: "packed-isolated-clipboard", setup(build) { build.onLoad({ filter: /raster-release-browser[.]ts$/u }, () => ({ contents: source, loader: "ts", resolveDir: dirname(target) })); } });
const release = await import(target);
await release.verifyRasterScenarios(resolve(folder), /^Isolated clipboard and history$/u, 1);

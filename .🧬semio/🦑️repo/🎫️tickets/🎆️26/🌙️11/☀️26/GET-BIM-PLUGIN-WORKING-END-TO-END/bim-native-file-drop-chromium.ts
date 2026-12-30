/** 🛬️ Proves that Chromium's native drag input delivers bytes to the exact held shell drop listener. */
import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { launchEditorPage } from "./bim-editor-driver.ts";
import { dispatchNativeFileDropV1 } from "./bim-acceptance-gaps.ts";

const source = resolve(process.env.BIM_SOURCE_ROOT ?? process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛬️natural-file-drop/🟦️.ts");
const bytes = await readFile(source);
assert.equal(Bun.SHA256.hash(bytes, "hex"), "543f6e86433b3825d744db6eb0796a41e384e4cc9ca3936b9f14b106a79ca57c");
const generated = resolve(import.meta.dir, "🗑️generated");
await mkdir(generated, { recursive: true });
const folder = await mkdtemp(join(generated, "desktop-drop-"));
const name = "Desktop-Drop.ifc";
const file = join(folder, name);
const payload = "ISO-10303-21;\nHEADER;\nENDSEC;\nDATA;\nENDSEC;\nEND-ISO-10303-21;\n";
const setup = `
  const roster: { name: string; text: string }[] = [];
  installNaturalFileDropV1(window, async (file) => { roster.push({ name: file.name, text: await file.text() }); });
  (globalThis as typeof globalThis & { acceptedDrops: typeof roster }).acceptedDrops = roster;
`;
try {
  await writeFile(file, payload);
  const { browser, page, errors } = await launchEditorPage();
  try {
    await page.setContent('<main data-slot="window" style="width: 200px; height: 200px"><canvas width="200" height="200"></canvas></main>');
    const js = new Bun.Transpiler({ loader: "ts" }).transformSync(bytes.toString("utf8") + "\n" + setup);
    await page.addScriptTag({ type: "module", content: js });
    await page.waitForFunction("Array.isArray(globalThis.acceptedDrops)");
    const highlight = page.locator("main[data-file-drop-target]");
    const over = () => highlight.waitFor({ state: "visible", timeout: 5000 });
    const read = () => page.evaluate("globalThis.acceptedDrops");
    await assert.rejects(dispatchNativeFileDropV1(page, [100, 100], file, async () => { await over(); throw Error("cancel before drop"); }), /cancel before drop/u);
    assert.deepEqual(await read(), []);
    await dispatchNativeFileDropV1(page, [100, 100], file, over);
    await highlight.waitFor({ state: "hidden", timeout: 5000 });
    await page.waitForFunction("globalThis.acceptedDrops.length === 1");
    assert.deepEqual(await read(), [{ name, text: payload }]);
    assert.deepEqual(errors, []);
    console.log("Chromium highlighted the exact shell window, cancelled one drag, and delivered the IFC name and original bytes once.");
  } finally { await browser.close(); }
} finally { await rm(folder, { recursive: true, force: true }); }

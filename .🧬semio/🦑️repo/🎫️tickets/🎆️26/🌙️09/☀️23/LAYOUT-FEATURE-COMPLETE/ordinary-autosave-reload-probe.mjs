import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
const check = `
    if (true) {
    await page.locator('[data-semio-browser-documents="saved"]').waitFor({ state: "visible", timeout: 45000 });
    await openArtifact();
    const expected = await snapshot();
    await page.reload({ waitUntil: "domcontentloaded", timeout: 45000 });
    await page.locator('[data-semio-browser-documents="saved"]').waitFor({ state: "visible", timeout: 45000 });
    await openArtifact();
    const reopened = await poll("autosaved document was reopened across reload", s => s.owner === owner && s.panels && same(s, expected), 45000);
    assert.deepEqual(reopened.windows, expected.windows);
    await openInspector();
    assert.equal(await textInput().inputValue(), contract.marker);
    await record("ordinary-autosave-reload", { reopened, text: contract.marker });
    report.complete = true;
    }

`;
Bun.plugin({ name: "Ordinary saved document reload witness", setup(builder) {
  builder.onLoad({filter: /browser-react-journey\.mjs$/}, async ({path}) => {
    const source = await readFile(path, "utf8");
    const anchor = '    if (editsOnly) { await openArtifact();';
    assert.equal(source.split(anchor).length, 2);
    const page = "  page = await context.newPage();";
    const hook = process.env.SEMIO_KEEP_CAMERA_WITNESS ? page + "\n  await (await import(" + JSON.stringify(new URL("./kept-window-camera-witness.mjs", import.meta.url).href) + ")).witness(page);" : page;
    assert.equal(source.split(page).length, 2);
    return { contents: source.replace(page, hook).replace(anchor, check + "\n    else " + anchor.trimStart()), loader: "js" };
  });
} });
await import(pathToFileURL(process.argv[2]).href);

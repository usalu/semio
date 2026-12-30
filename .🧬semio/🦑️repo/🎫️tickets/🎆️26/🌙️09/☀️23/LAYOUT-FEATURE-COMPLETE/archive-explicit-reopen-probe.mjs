import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";

const check = `
    const reopen = page.locator('[data-semio-browser-document-action="reopen"]:visible');
    assert.match(await (await one(reopen, "reopen remembered browser document")).getAttribute("aria-label") ?? "", /^Reopen last document:/);
    const reloaded = page.waitForEvent("framenavigated", { predicate: frame => frame === page.mainFrame(), timeout: 30000 });
    await reopen.click();
    const discard = page.locator('[data-semio-browser-document-action="discard"]:visible');
    const decision = await Promise.race([reloaded.then(() => "reloaded"), discard.waitFor({ state: "visible", timeout: 30000 }).then(() => "discard")]);
    if (decision === "discard") await discard.click();
    await reloaded;
    await page.locator('[data-semio-browser-documents="saved"]').waitFor({ state: "visible", timeout: 45000 });
    await openArtifact();
    const reopened = await poll("original saved document was reopened", s => s.owner === owner && s.panels && same(s, changed), 45000);
    assert.deepEqual(reopened.windows, windows);
    await openInspector();
    assert.equal(await textInput().inputValue(), contract.originalOnlyMarker);
    await record("explicit-reopen-original-saved-document", { reopened, originalPage: extra[0], originalStory: contract.originalOnlyMarker });
`;
assert.equal(process.env.SEMIO_LAYOUT_ARCHIVE_COVERAGE, "1");
const journey = process.argv[2];
Bun.plugin({ name: "Explicit saved document reopen witness", setup(builder) {
  builder.onLoad({filter: /browser-react-journey\.mjs$/}, async ({path}) => {
    const source = await readFile(path, "utf8");
    const diverged = '    const windows = (await snapshot()).windows;\n    await closeArtifact();\n    const pending = page.waitForEvent("filechooser", { timeout: 30000 });';
    const restored = '    report.complete = true; }';
    assert.equal(source.split(diverged).length, 2);
    assert.equal(source.split(restored).length, 2);
    const awaitSave = '    await page.locator(\'[data-semio-browser-documents="saved"]\').waitFor({ state: "visible", timeout: 45000 });\n';
    return { contents: source.replace(diverged, awaitSave + diverged).replace(restored, check + "\n" + restored), loader: "js" };
  });
} });
await import(pathToFileURL(journey).href);

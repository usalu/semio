import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { root, session } from "../../../🌙️11/☀️20/COMPLETE-THE-WELL-KNOWN-XLSX-ARTIFACT-AND-EDITOR/e2e-harness.ts";
import { readXlsx } from "../../../../../../../🌎️hub/🧪️tests/🚪️io-matrix/🟦️.ts";

const source = join(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🔒️strict/🧪️tests/🧫️fixtures/🔒️reuse-marketplaces-strict.xlsx");
const locale = process.argv[2] === "de" ? "de" : "en";
const origin = new URL(process.argv[3] ?? "http://127.0.0.1:6073/");
assert.equal(origin.hostname, "127.0.0.1");
const out = fileURLToPath(new URL("./🗑️generated/xlsx-kept-reopen-" + locale + "/", import.meta.url));
await mkdir(out, { recursive: true });
const bytes = await readFile(source);
const run = await session(locale, origin.href, out);
const cell = run.page.locator('input[aria-label="A1"]').filter({ visible: true }).first();
const results = [];

try {
  await run.boot();
  for (let iteration = 1; iteration <= 4; iteration++) {
    await run.clearNotices();
    const name = "Kept-Strict-" + iteration + ".xlsx";
    const original = await run.openViaPicker(bytes, name);
    assert.ok(original.opened.length, JSON.stringify(original.notes));
    const mounted = await run.waitFor(60000, async () => await cell.count() > 0 && await cell.inputValue() === "ID");
    assert.ok(mounted, "the strict workbook's A1 must mount");
    const edited = "Kept document " + locale + " " + iteration;
    await cell.fill(edited);
    await cell.press("Enter");
    assert.ok(await run.waitFor(60000, async () => await cell.inputValue() === edited && await cell.getAttribute("data-draft-dirty") === null));
    const downloaded = await run.download(() => run.clickAction("saveArtifactFile"), join(out, name));
    assert.ok(downloaded.ok, JSON.stringify(downloaded.notes));
    assert.equal(downloaded.name, name);
    const exported = await readXlsx(run.page, await readFile(downloaded.path), "A1");
    assert.equal(exported.valid, true);
    assert.equal(exported.text, edited);

    const keptId = await run.waitFor(60000, () => run.page.locator('[data-semio-local-document-id][aria-current="true"]').first().getAttribute("data-semio-local-document-id", { timeout: 500 }).catch(() => null));
    assert.ok(keptId, "the local catalog must list the kept workbook");
    await run.closeWindows(original.opened);
    const before = await run.windowIds();
    assert.ok(original.opened.every(id => !before.includes(id)), "the first editor windows must close");
    const noticeCount = (await run.notices()).length;
    await run.page.locator("[data-semio-local-document-id=" + JSON.stringify(keptId) + "]").first().click({ timeout: 30000 });
    const reopened = await run.waitFor(120000, async () => {
      const shown = (await run.windowIds()).filter(id => !before.includes(id));
      return shown.length && (await run.notices()).slice(noticeCount).some(note => note.startsWith("shell.documentTransfer.file-opened|")) ? shown : null;
    });
    assert.ok(reopened?.length, "the kept file must remount its editor windows");
    assert.ok(await run.waitFor(60000, async () => await cell.count() > 0 && await cell.inputValue() === edited), "the reopened editor must render the saved edit");
    results.push({ iteration, keptId, exported: exported.text, reopened });
    await run.closeWindows(reopened);
  }
  assert.deepEqual(run.faults, []);
  assert.ok(run.verdicts.every(verdict => verdict.status === "pass"));
} finally {
  await run.shot("current");
  await writeFile(join(out, "reopen-evidence.json"), JSON.stringify({ locale, origin: origin.href, results, notices: await run.notices(), faults: run.faults, verdicts: run.verdicts }, null, 2));
  await run.browser.close();
}

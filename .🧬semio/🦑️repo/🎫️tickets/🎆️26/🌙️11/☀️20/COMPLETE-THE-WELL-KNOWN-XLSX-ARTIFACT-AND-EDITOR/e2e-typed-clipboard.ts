import assert from "node:assert/strict";
import {join} from "node:path";
import {formulaWorkbook} from "./e2e-fixture.ts";
import {session} from "./e2e-harness.ts";
import {oracle, workbook} from "./e2e-workbook.ts";

const [serve] = process.argv.slice(2);
assert.ok(serve, "Expected the URL of a shell serving the typed clipboard component");
const out = join(import.meta.dir, "🗑️generated", "e2e", "typed-clipboard");
const s = await session("en", serve, out, {channel: "chromium"});
const {page, waitFor} = s;
const editor = workbook(s);
const mod = process.platform === "darwin" ? "Meta" : "Control";
const grid = page.getByRole("grid", {name: "Calc", exact: true}).first();
const tokenFormat = "web application/x-semio-clipboard-id";
const text = "00123";

async function select(ref: string) {
  const cell = grid.locator(`[data-table-cell-id$="!${ref}"]`).first();
  await cell.click();
  assert.ok(await waitFor(8_000, async () => await cell.getAttribute("aria-selected") === "true"), `Calc!${ref} is not selected`);
}

async function press(chord: string) {
  await page.evaluate(() => (document.activeElement instanceof HTMLElement ? document.activeElement.blur() : undefined));
  await page.keyboard.press(chord);
}

async function displayed(ref: string, value: string) {
  assert.ok(await waitFor(20_000, async () => await editor.value("Calc", ref) === value), `Expected Calc!${ref} to show ${JSON.stringify(value)}`);
}

try {
  await s.boot();
  await page.context().grantPermissions(["clipboard-read", "clipboard-write"], {origin: new URL(serve).origin});
  const opened = await s.openViaPicker(formulaWorkbook(), "Clipboard.xlsx");
  assert.ok(opened.opened.length, JSON.stringify(opened.notes));
  assert.ok(await editor.setCell("Calc", "C2", "'" + text, text));

  await select("C2");
  await press(`${mod}+c`);
  assert.ok(await waitFor(8_000, () => page.evaluate(async ({text, format}) => {
    const items = await navigator.clipboard.read();
    return items.some(item => item.types.includes(format)) && await navigator.clipboard.readText() === text;
  }, {text, format: tokenFormat})), "Copied spreadsheet text should carry native clipboard identity");

  await select("D2");
  await press(`${mod}+v`);
  await displayed("D2", text);

  await page.evaluate(text => navigator.clipboard.writeText(text), text);
  const externalFormats = await page.evaluate(async () => (await navigator.clipboard.read()).flatMap(item => item.types));
  assert.ok(!externalFormats.includes(tokenFormat), "The external clipboard replacement must not retain spreadsheet identity");

  await select("E2");
  await press(`${mod}+v`);
  await displayed("E2", "123");
  await press(`${mod}+z`);
  await displayed("E2", "");
  await press(`${mod}+Shift+z`);
  await displayed("E2", "123");

  const savedPath = join(out, "typed-clipboard.xlsx");
  const saved = await s.download(() => s.clickAction("saveArtifactFile"), savedPath);
  assert.ok(saved.ok, JSON.stringify(saved.notes));
  const {C2, D2, E2} = oracle(savedPath).sheets.Calc.cells;
  assert.deepEqual([C2.type, C2.value, D2.type, D2.value, E2.type, E2.value], ["s", text, "s", text, "n", 123]);
  assert.deepEqual(s.faults, []);
  console.log("XLSX browser preserved native text and inferred the type of identical external clipboard text");
} catch (error) {
  await s.shot("typed-clipboard-failed");
  throw error;
} finally {
  await s.browser.close();
}

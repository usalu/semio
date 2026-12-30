/** 🧊 Receipt-pinned XLSX View menu freeze/unfreeze journey.
 * Usage: bun freeze-menu-journey.ts [en] [de] --url=http://127.0.0.1:6290/ --receipt-sha256=<sha256>
 * `--list` reports the standalone assertions without launching a browser.
 */
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const scenarios = ["freeze-menu", "freeze-scroll", "freeze-save", "unfreeze-menu", "unfreeze-scroll", "unfreeze-save", "undo-redo"] as const;
const args = process.argv.slice(2);
if (args.includes("--list")) { console.log(scenarios.join("\n")); process.exit(0); }
assert(args.every(arg => arg === "en" || arg === "de" || arg.startsWith("--url=") || arg.startsWith("--receipt-sha256=")), "unknown argument");
const url = args.find(arg => arg.startsWith("--url="))?.slice(6) ?? "http://127.0.0.1:6290/";
const receipt = args.find(arg => arg.startsWith("--receipt-sha256="))?.slice("--receipt-sha256=".length) ?? "";
assert(/^[a-f0-9]{64}$/u.test(receipt), "provide --receipt-sha256=<candidate site receipt SHA-256>");
const locales = args.filter((arg): arg is "en" | "de" => arg === "en" || arg === "de");
if (locales.length === 0) locales.push("en", "de");
const here = dirname(fileURLToPath(import.meta.url));
const fixture = JSON.parse(readFileSync(join(here, "freeze-menu-journey.json"), "utf8")) as {
  sheet: string; file: string; rowCount: number; header: string; rowPrefix: string; scrollTop: number; minimumScrolledRow: number;
  locales: Record<"en" | "de", { menu: string; freeze: string; unfreeze: string }>;
};
const { verifyServedReceipt } = await import("./xlsx-release-receipt.ts");
const { session, root } = await import("./xlsx-window-model-harness.ts");
const { workbook } = await import("./xlsx-user-workbook.ts");
const dialect = process.env.XLSX_DIALECT ?? "transitional";
assert(["base", "transitional", "*"].includes(dialect), "this fixture supports transitional or wildcard Base, not Strict");
const editorId = `s.stdio.xlsx@ecma-376/${dialect === "base" ? "*" : dialect}#editor`;
const python = process.env.XLSX_ORACLE_PYTHON ?? join(root, process.platform === "win32" ? ".venv/Scripts/python.exe" : ".venv/bin/python");
const out = join(here, "🗑️generated", "freeze-menu-journey"); mkdirSync(out, { recursive: true });
const verdicts: { locale: string; step: string; status: "pass" | "fail"; detail?: string }[] = [];
let failed = false;
await verifyServedReceipt(url, receipt);
for (const locale of locales) {
  const localeOut = join(out, locale); mkdirSync(localeOut, { recursive: true });
  const s = await session(locale, url, localeOut);
  const { page, waitFor } = s;
  let current = "boot";
  const step = async (name: typeof scenarios[number], action: () => Promise<void>) => {
    current = name; await action(); verdicts.push({ locale, step: name, status: "pass" }); console.log(`[${locale}] PASS ${name}`);
  };
  try {
    await s.boot();
    assert(s.verdicts.every(verdict => verdict.status !== "fail"), "shell boot or locale failed");
    const cells = Array.from({ length: fixture.rowCount }, (_, index) => ({ ref: `A${index + 1}`, value: index === 0 ? fixture.header : `${fixture.rowPrefix}${index + 1}` }));
    const opened = await s.openViaPicker(workbook([{ name: fixture.sheet, cells }]), fixture.file, 1, editorId);
    assert(opened.opened.length > 0, `workbook did not open: ${JSON.stringify(opened.notes)}`);
    const grid = page.getByRole("grid", { name: fixture.sheet, exact: true }).first();
    await grid.waitFor({ state: "visible", timeout: 120_000 });
    const scroller = grid.locator('[data-slot="table-window-scroll"]').first();
    await scroller.waitFor({ state: "visible", timeout: 30_000 });
    const row = (index: number) => grid.locator(`[data-table-row-index="${index}"]`).first();
    const rowText = async (index: number) => (await row(index).evaluate(element => element.querySelector("input")?.value ?? element.textContent ?? "").catch(() => "")).trim();
    assert(await waitFor(60_000, async () => (await rowText(0)).includes(fixture.header) && (await rowText(1)).includes(`${fixture.rowPrefix}2`)), "A1 and A2 were not rendered initially");
    const invoke = async (id: "freeze-top-row" | "unfreeze-panes", label: string) => {
      const menu = page.locator('[id="ui.menuBar.view"]').first(); await menu.waitFor({ state: "visible", timeout: 30_000 });
      assert.equal((await menu.textContent())?.trim(), fixture.locales[locale].menu);
      if ((await menu.getAttribute("aria-expanded")) !== "true") await menu.click();
      const entry = page.locator(`[role="menuitem"][id$=".${id}"]`).first(); await entry.waitFor({ state: "visible", timeout: 30_000 });
      assert((await entry.textContent())?.includes(label), `View menu does not label ${id} as ${label}`);
      await entry.click();
      const argument = page.locator(`input[id^="command."][id$=".${id}.arg.name.input"]`).first();
      await argument.waitFor({ state: "visible", timeout: 30_000 }); await argument.fill(fixture.sheet);
      const execute = page.locator(`[id^="command-"][id$=".${id}-execute"]`).first();
      assert(await waitFor(30_000, () => execute.isEnabled()), `${id} did not accept its worksheet name`);
      await execute.click();
    };
    const position = async () => row(0).evaluate(element => getComputedStyle(element).position).catch(() => "missing");
    const waitFrozen = async (frozen: boolean) => assert(await waitFor(60_000, async () => (await position()) === (frozen ? "sticky" : "static")), `first row did not become ${frozen ? "sticky" : "non-sticky"}`);
    const scroll = async () => {
      await scroller.evaluate((element, top) => { element.scrollTop = top; element.dispatchEvent(new Event("scroll", { bubbles: true })); }, fixture.scrollTop);
      assert(await waitFor(60_000, async () => (await scroller.evaluate(element => element.scrollTop)) > 0 && await grid.locator(`[data-table-row-index]`).evaluateAll((rows, minimum) => rows.some(row => Number(row.getAttribute("data-table-row-index")) >= minimum), fixture.minimumScrolledRow)), "the grid did not materialize later rows after scrolling");
    };
    const atTop = async () => { await scroller.evaluate(element => { element.scrollTop = 0; element.dispatchEvent(new Event("scroll", { bubbles: true })); }); assert(await waitFor(60_000, () => row(0).isVisible()), "the first row did not rematerialize"); };
    const save = async (name: string, freeze: string | null) => {
      const path = join(localeOut, `${name}.xlsx`);
      const saved = await s.download(async () => { await s.clickAction("saveArtifactFile"); }, path, 180_000);
      assert(saved.ok, `Save File failed: ${JSON.stringify(saved.notes)}`);
      const expected = join(localeOut, `${name}.expect.json`);
      writeFileSync(expected, JSON.stringify({ sheetNames: [fixture.sheet], cells: { [`${fixture.sheet}!A1`]: fixture.header, [`${fixture.sheet}!A2`]: `${fixture.rowPrefix}2`, [`${fixture.sheet}!A${fixture.rowCount}`]: `${fixture.rowPrefix}${fixture.rowCount}` }, freeze: { [fixture.sheet]: freeze } }));
      const oracle = spawnSync(python, ["-I", "-W", "ignore", join(here, "xlsx-window-model-oracle.py"), path, expected], { encoding: "utf8", timeout: 120_000 });
      assert.equal(oracle.status, 0, `openpyxl disagrees: ${oracle.stderr.slice(0, 800)} ${oracle.stdout.slice(0, 800)} ${oracle.error?.message ?? ""}`);
    };
    await step("freeze-menu", async () => { await invoke("freeze-top-row", fixture.locales[locale].freeze); await waitFrozen(true); });
    await step("freeze-scroll", async () => {
      await scroll();
      assert.equal(await position(), "sticky", "frozen row lost sticky positioning");
      const first = await row(0).boundingBox(); const viewport = await scroller.boundingBox();
      assert(first && viewport && first.y >= viewport.y - 1 && first.y + first.height <= viewport.y + viewport.height + 1, "frozen row is outside the scroll viewport");
      await atTop();
    });
    await step("freeze-save", () => save("frozen", "A2"));
    await step("unfreeze-menu", async () => { await invoke("unfreeze-panes", fixture.locales[locale].unfreeze); await waitFrozen(false); });
    await step("unfreeze-scroll", async () => {
      await scroll();
      const first = await row(0).count() ? await row(0).boundingBox() : null; const viewport = await scroller.boundingBox();
      assert(viewport, "scroll viewport disappeared");
      assert(!first || first.y + first.height <= viewport.y || first.y >= viewport.y + viewport.height, "first row stayed in the scroll viewport after unfreezing");
      await atTop();
    });
    await step("unfreeze-save", () => save("unfrozen", null));
    await step("undo-redo", async () => {
      const mod = process.platform === "darwin" ? "Meta" : "Control";
      await row(0).focus(); await page.keyboard.press(`${mod}+z`); await waitFrozen(true);
      await row(0).focus(); await page.keyboard.press(`${mod}+Shift+z`); await waitFrozen(false);
    });
    assert.deepEqual(s.faults, [], "page or shell fault during journey"); await s.shot("freeze-menu-complete");
  } catch (error) {
    failed = true; verdicts.push({ locale, step: current, status: "fail", detail: String(error).slice(0, 1200) });
    await s.shot(`failed-${current}`); console.error(`[${locale}] FAIL ${current}: ${String(error)}`);
  } finally {
    await s.browser.close();
    try { await verifyServedReceipt(url, receipt); } catch (error) { failed = true; verdicts.push({ locale, step: "receipt", status: "fail", detail: String(error).slice(0, 1200) }); }
    writeFileSync(join(out, "verdicts.json"), `${JSON.stringify({ url, receiptSha256: receipt, verdicts }, null, 2)}\n`);
  }
}
if (failed) process.exitCode = 1;

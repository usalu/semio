/** 🍔 Receipt-pinned XLSX File menu journey using current shell and grid controls.
 * Usage: bun file-menu-journey.ts [en] [de] --url=http://127.0.0.1:6290/ --receipt-sha256=<sha256>
 * `--list` reports the standalone assertions without launching a browser.
 */
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const scenarios = ["dirty-f10-escape", "menu-save-file", "menu-open-file"] as const;
const args = process.argv.slice(2);
if (args.includes("--list")) { console.log(scenarios.join("\n")); process.exit(0); }
assert(args.every(arg => arg === "en" || arg === "de" || arg.startsWith("--url=") || arg.startsWith("--receipt-sha256=")), "unknown argument");
const url = args.find(arg => arg.startsWith("--url="))?.slice(6) ?? "http://127.0.0.1:6290/";
const receipt = args.find(arg => arg.startsWith("--receipt-sha256="))?.slice("--receipt-sha256=".length) ?? "";
assert(/^[a-f0-9]{64}$/u.test(receipt), "provide --receipt-sha256=<candidate site receipt SHA-256>");
const locales = args.filter((arg): arg is "en" | "de" => arg === "en" || arg === "de");
if (locales.length === 0) locales.push("en", "de");
const here = dirname(fileURLToPath(import.meta.url));
const fixture = JSON.parse(readFileSync(join(here, "file-menu-journey.json"), "utf8")) as {
  first: { file: string; sheet: string; cells: { ref: string; value: string }[] };
  second: { file: string; sheet: string; cells: { ref: string; value: string }[] };
  edited: string; menu: Record<"en" | "de", string>;
};
const { verifyServedReceipt } = await import("./xlsx-release-receipt.ts");
const { session, root } = await import("./xlsx-window-model-harness.ts");
const { workbook } = await import("./xlsx-user-workbook.ts");
const dialect = process.env.XLSX_DIALECT ?? "transitional";
assert(["base", "transitional", "*"].includes(dialect), "this fixture supports transitional or wildcard Base, not Strict");
const editorId = `s.stdio.xlsx@ecma-376/${dialect === "base" ? "*" : dialect}#editor`;
const python = process.env.XLSX_ORACLE_PYTHON ?? join(root, process.platform === "win32" ? ".venv/Scripts/python.exe" : ".venv/bin/python");
const out = join(here, "🗑️generated", "file-menu-journey");
mkdirSync(out, { recursive: true });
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
    const opened = await s.openViaPicker(workbook([{ name: fixture.first.sheet, cells: fixture.first.cells }]), fixture.first.file, 1, editorId);
    assert(opened.opened.length > 0, `first workbook did not open: ${JSON.stringify(opened.notes)}`);
    const grid = page.getByRole("grid", { name: fixture.first.sheet, exact: true }).first();
    await grid.waitFor({ state: "visible", timeout: 120_000 });
    const cell = grid.locator('[data-table-cell-id$="!A1"]').first();
    const file = page.locator('[id="ui.menuBar.file"]').first();
    const openFileMenu = async () => {
      await file.waitFor({ state: "visible", timeout: 30_000 });
      assert.equal((await file.textContent())?.trim(), fixture.menu[locale]);
      if ((await file.getAttribute("aria-expanded")) !== "true") await file.click();
      assert(await waitFor(15_000, async () => (await file.getAttribute("aria-expanded")) === "true"), "File menu did not open");
    };
    const menuAction = (id: "saveArtifactFile" | "openArtifactFile") => page.locator(`[role="menuitem"][id$=".${id}"]`).first();
    await step("dirty-f10-escape", async () => {
      await cell.click({ timeout: 30_000 });
      const input = cell.locator("input:not([readonly])").first();
      await input.waitFor({ state: "visible", timeout: 30_000 });
      await input.fill(fixture.edited);
      assert(await input.evaluate(element => element === document.activeElement), "dirty cell input did not own focus");
      await page.keyboard.press("F10");
      assert(await waitFor(15_000, () => file.evaluate(element => element === document.activeElement)), "F10 did not focus the File menu");
      await page.keyboard.press("ArrowDown");
      assert(await waitFor(15_000, async () => (await file.getAttribute("aria-expanded")) === "true"), "ArrowDown did not open File");
      await page.keyboard.press("Escape");
      assert(await waitFor(15_000, async () => (await file.getAttribute("aria-expanded")) === "false"), "Escape did not dismiss File");
    });
    await step("menu-save-file", async () => {
      const path = join(localeOut, "saved.xlsx");
      const saved = await s.download(async () => {
        await openFileMenu();
        const action = menuAction("saveArtifactFile"); await action.waitFor({ state: "visible", timeout: 30_000 }); await action.click();
      }, path, 180_000);
      assert(saved.ok, `File menu Save File did not download: ${JSON.stringify(saved.notes)}`);
      const expected = join(localeOut, "saved.expect.json");
      writeFileSync(expected, JSON.stringify({ sheetNames: [fixture.first.sheet], cells: { [`${fixture.first.sheet}!A1`]: fixture.edited, [`${fixture.first.sheet}!B1`]: "keep" }, exactSheets: [fixture.first.sheet] }));
      const oracle = spawnSync(python, ["-I", "-W", "ignore", join(here, "xlsx-window-model-oracle.py"), path, expected], { encoding: "utf8", timeout: 120_000 });
      assert.equal(oracle.status, 0, `openpyxl disagrees: ${oracle.stderr.slice(0, 800)} ${oracle.stdout.slice(0, 800)} ${oracle.error?.message ?? ""}`);
    });
    await step("menu-open-file", async () => {
      s.offer(workbook([{ name: fixture.second.sheet, cells: fixture.second.cells }]), fixture.second.file);
      await openFileMenu();
      const action = menuAction("openArtifactFile"); await action.waitFor({ state: "visible", timeout: 30_000 }); await action.click();
      const next = page.getByRole("grid", { name: fixture.second.sheet, exact: true }).first();
      await next.waitFor({ state: "visible", timeout: 120_000 });
      const target = next.locator('[data-table-cell-id$="!A1"]').first();
      assert(await waitFor(60_000, async () => (await target.evaluate(element => element.querySelector("input")?.value ?? element.textContent ?? "").catch(() => "")).includes(fixture.second.cells[0]!.value)), "menu-opened workbook did not show A1");
    });
    assert.deepEqual(s.faults, [], "page or shell fault during journey");
    await s.shot("file-menu-opened");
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

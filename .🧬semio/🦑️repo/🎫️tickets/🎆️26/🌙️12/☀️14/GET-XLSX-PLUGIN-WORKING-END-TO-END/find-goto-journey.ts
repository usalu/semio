/** 🔎 Receipt-pinned browser journey for the live XLSX Find and Go-to engagements.
 * Usage: bun find-goto-journey.ts [en] [de] --url=http://127.0.0.1:6290/ --receipt-sha256=<sha256>
 * `--list` only lists the named assertions. Find scans cached formula values; Escape covers an unsubmitted draft.
 */
import assert from "node:assert/strict";
import { readFileSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const scenarios = ["mod-f-find", "escape-find-draft", "find-text", "find-formula-cache", "escape-goto-draft", "goto-offscreen"] as const;
const args = process.argv.slice(2);
if (args.includes("--list")) { console.log(scenarios.join("\n")); process.exit(0); }
assert(args.every(arg => arg === "en" || arg === "de" || arg.startsWith("--url=") || arg.startsWith("--receipt-sha256=")), "unknown argument");
const url = args.find(arg => arg.startsWith("--url="))?.slice(6) ?? "http://127.0.0.1:6290/";
const receipt = args.find(arg => arg.startsWith("--receipt-sha256="))?.slice("--receipt-sha256=".length) ?? "";
assert(/^[a-f0-9]{64}$/u.test(receipt), "provide --receipt-sha256=<candidate site receipt SHA-256>");
const locales = args.filter((arg): arg is "en" | "de" => arg === "en" || arg === "de");
if (locales.length === 0) locales.push("en", "de");
const here = dirname(fileURLToPath(import.meta.url));
const fixture = JSON.parse(readFileSync(join(here, "find-goto-journey.json"), "utf8")) as {
  sheet: string; file: string; cells: { ref: string; value: string; formula?: string }[];
  text: { query: string; cell: string }; formulaCache: { query: string; cell: string };
  goTo: string; cancelledDraft: string; locales: Record<"en" | "de", { find: string; goTo: string }>;
};
const { verifyServedReceipt } = await import("./xlsx-release-receipt.ts");
const { matrix, session } = await import("./xlsx-window-model-harness.ts");
const { workbook } = await import("./xlsx-user-workbook.ts");
const dialect = process.env.XLSX_DIALECT ?? "transitional";
assert(["base", "transitional", "*"].includes(dialect), "this fixture supports transitional or wildcard Base, not Strict");
const editorId = `s.stdio.xlsx@ecma-376/${dialect === "base" ? "*" : dialect}#editor`;
const out = join(here, "🗑️generated", "find-goto-journey");
mkdirSync(out, { recursive: true });
const verdicts: { locale: string; step: string; status: "pass" | "fail"; detail?: string }[] = [];
let failed = false;
await verifyServedReceipt(url, receipt);
for (const locale of locales) {
  const s = await session(locale, url, join(out, locale));
  const { page, waitFor } = s;
  let current = "boot";
  const step = async (name: typeof scenarios[number], action: () => Promise<void>) => {
    current = name;
    await action();
    verdicts.push({ locale, step: name, status: "pass" });
    console.log(`[${locale}] PASS ${name}`);
  };
  try {
    await s.boot();
    assert(s.verdicts.every(verdict => verdict.status !== "fail"), "shell boot or locale failed");
    const bytes = workbook([{ name: fixture.sheet, cells: fixture.cells }]);
    const opened = await s.openViaPicker(bytes, fixture.file, 1, editorId);
    assert(opened.opened.length > 0, `workbook did not open: ${JSON.stringify(opened.notes)}`);
    const grid = page.getByRole("grid", { name: fixture.sheet, exact: true }).first();
    await grid.waitFor({ state: "visible", timeout: 120_000 });
    const owner = grid.locator('xpath=ancestor::*[@data-slot="window"][1]');
    const cell = (address: string) => grid.locator(`[data-table-cell-id$="!${address}"]`).first();
    const selected = async (address: string) => !!(await waitFor(60_000, async () => {
      const target = cell(address);
      return (await target.isVisible().catch(() => false)) && (await target.getAttribute("aria-selected").catch(() => null)) === "true";
    }));
    await cell("A1").click({ timeout: 30_000 });
    assert(await selected("A1"), "A1 did not become selected");
    const activate = async (tool: "findCells" | "goToCell", label: string) => {
      const button = page.locator(`[id="tool.${tool}"]`).first();
      if (!(await button.isVisible().catch(() => false))) await matrix.clickUncovered(page, '[id="framework.category.tool"]');
      await button.waitFor({ state: "visible", timeout: 30_000 });
      const active = (await button.getAttribute("aria-pressed")) === "true" || (await button.getAttribute("aria-selected")) === "true" || (await button.getAttribute("data-state")) === "on";
      if (!active) await button.click();
      const prefix = tool === "findCells" ? "xlsx-find/" : "xlsx-go-to/";
      const input = owner.locator(`input[id^="${prefix}"]`).first();
      if (!(await input.isVisible().catch(() => false))) {
        const toggle = owner.locator('[id$=".search.toggle"]').first();
        if (await toggle.isVisible().catch(() => false)) await toggle.click();
      }
      await input.waitFor({ state: "visible", timeout: 30_000 });
      assert.equal(await input.getAttribute("placeholder"), label);
      return input;
    };
    const cancelDraft = async (input: Awaited<ReturnType<typeof activate>>, value: string, remains: string) => {
      await input.fill(value);
      await input.press("Escape");
      assert.equal(await input.inputValue(), "", "Escape must clear the unsubmitted engagement draft");
      await page.waitForTimeout(800);
      assert(await selected(remains), `Escape changed the ${remains} selection`);
    };
    let input = owner.locator('input[id^="xlsx-find/"]').first();
    await step("mod-f-find", async () => {
      await page.keyboard.press("ControlOrMeta+f");
      await input.waitFor({ state: "visible", timeout: 30_000 });
      assert.equal(await input.getAttribute("placeholder"), fixture.locales[locale].find);
      assert(await waitFor(30_000, () => input.evaluate((field) => document.activeElement === field)), "Mod+F did not focus the worksheet query");
      await input.fill(fixture.cancelledDraft);
      await input.press("ControlOrMeta+f");
      assert.equal(await input.inputValue(), fixture.cancelledDraft, "repeated Mod+F changed the query draft");
      assert(await input.evaluate((field) => document.activeElement === field), "repeated Mod+F moved focus");
      assert(await selected("A1"), "opening Find changed the selected cell");
    });
    await step("escape-find-draft", () => cancelDraft(input, fixture.cancelledDraft, "A1"));
    await step("find-text", async () => {
      input = await activate("findCells", fixture.locales[locale].find);
      await input.fill(fixture.text.query); await input.press("Enter");
      assert(await selected(fixture.text.cell), `Find did not select ${fixture.text.cell}`);
    });
    await step("find-formula-cache", async () => {
      input = await activate("findCells", fixture.locales[locale].find);
      await input.fill(fixture.formulaCache.query); await input.press("Enter");
      assert(await selected(fixture.formulaCache.cell), `Find did not select formula cache ${fixture.formulaCache.cell}`);
    });
    await step("escape-goto-draft", async () => {
      assert(!(await cell(fixture.goTo).isVisible().catch(() => false)), "Go-to target should start offscreen");
      input = await activate("goToCell", fixture.locales[locale].goTo);
      await cancelDraft(input, fixture.goTo, fixture.formulaCache.cell);
      assert(!(await cell(fixture.goTo).isVisible().catch(() => false)), "cancelled Go-to revealed the target");
    });
    await step("goto-offscreen", async () => {
      input = await activate("goToCell", fixture.locales[locale].goTo);
      await input.fill(fixture.goTo); await input.press("Enter");
      assert(await selected(fixture.goTo), `Go-to did not reveal and select ${fixture.goTo}`);
    });
    assert.deepEqual(s.faults, [], "page or shell fault during journey");
    await s.shot("find-goto-selected");
  } catch (error) {
    failed = true;
    verdicts.push({ locale, step: current, status: "fail", detail: String(error).slice(0, 1200) });
    await s.shot(`failed-${current}`);
    console.error(`[${locale}] FAIL ${current}: ${String(error)}`);
  } finally {
    await s.browser.close();
    try { await verifyServedReceipt(url, receipt); } catch (error) {
      failed = true;
      verdicts.push({ locale, step: "receipt", status: "fail", detail: String(error).slice(0, 1200) });
    }
    writeFileSync(join(out, "verdicts.json"), `${JSON.stringify({ url, receiptSha256: receipt, verdicts }, null, 2)}\n`);
  }
}
if (failed) process.exitCode = 1;

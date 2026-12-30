/** 📚 Receipt-pinned XLSX Actions menu worksheet lifecycle journey. */
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const scenarios = ["add", "rename", "move", "remove", "save-removed", "undo-remove", "save-restored"] as const;
const args = process.argv.slice(2);
if (args.includes("--list")) { console.log(scenarios.join("\n")); process.exit(0); }
assert(args.every(arg => arg === "en" || arg === "de" || arg.startsWith("--url=") || arg.startsWith("--receipt-sha256=")), "unknown argument");
const url = args.find(arg => arg.startsWith("--url="))?.slice(6) ?? "http://127.0.0.1:6290/";
const receipt = args.find(arg => arg.startsWith("--receipt-sha256="))?.slice("--receipt-sha256=".length) ?? "";
assert(/^[a-f0-9]{64}$/u.test(receipt), "provide --receipt-sha256=<candidate site receipt SHA-256>");
const locales = args.filter((arg): arg is "en" | "de" => arg === "en" || arg === "de");
if (!locales.length) locales.push("en", "de");
const here = dirname(fileURLToPath(import.meta.url));
const fixture = JSON.parse(readFileSync(join(here, "worksheet-lifecycle-journey.json"), "utf8")) as {
  file: string; initial: {name: string; cells: {ref: string; value: string}[]}[]; add: string; rename: string; remove: string; movePosition: number;
  orders: Record<"initial" | "add" | "rename" | "move" | "remove" | "undo", string[]>;
  locales: Record<"en" | "de", {menu: string; add: string; rename: string; move: string; remove: string; navigatorRename: string}>;
};
const { verifyServedReceipt } = await import("./xlsx-release-receipt.ts");
const { session, root } = await import("./xlsx-window-model-harness.ts");
const { workbook } = await import("./xlsx-user-workbook.ts");
const dialect = process.env.XLSX_DIALECT ?? "transitional";
assert(["base", "transitional", "*"].includes(dialect), "this fixture supports transitional or wildcard Base, not Strict");
const editorId = `s.stdio.xlsx@ecma-376/${dialect === "base" ? "*" : dialect}#editor`;
const python = process.env.XLSX_ORACLE_PYTHON ?? join(root, process.platform === "win32" ? ".venv/Scripts/python.exe" : ".venv/bin/python");
const out = join(here, "🗑️generated", "worksheet-lifecycle-journey"); mkdirSync(out, { recursive: true });
const verdicts: {locale: string; step: string; status: "pass" | "fail"; detail?: string}[] = [];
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
    const opened = await s.openViaPicker(workbook(fixture.initial), fixture.file, 1, editorId);
    assert(opened.opened.length > 0, `workbook did not open: ${JSON.stringify(opened.notes)}`);
    const navigator = () => page.locator('[data-slot="window"]').filter({ has: page.locator('[data-ui-node-key="xlsx-sheets"]') }).first();
    const order = () => navigator().getByRole("textbox", { name: fixture.locales[locale].navigatorRename, exact: true }).evaluateAll(boxes => boxes.map(box => (box as HTMLInputElement).value));
    const waitOrder = async (expected: string[]) => assert(await waitFor(120_000, async () => JSON.stringify(await order().catch(() => [])) === JSON.stringify(expected)), `navigator order ${JSON.stringify(await order().catch(() => []))}, expected ${JSON.stringify(expected)}`);
    await waitOrder(fixture.orders.initial);
    const invoke = async (id: string, label: string, values: Record<string, string>) => {
      const menu = page.locator('[id="ui.menuBar.actions"]').first(); await menu.waitFor({ state: "visible", timeout: 30_000 });
      assert.equal((await menu.textContent())?.trim(), fixture.locales[locale].menu);
      if ((await menu.getAttribute("aria-expanded")) !== "true") await menu.click();
      const entry = page.locator(`[role="menuitem"][id$=".${id}"]`).first(); await entry.waitFor({ state: "visible", timeout: 30_000 });
      assert((await entry.textContent())?.includes(label), `Actions menu does not label ${id} as ${label}`); await entry.click();
      for (const [field, value] of Object.entries(values)) {
        const input = page.locator(`input[id^="command."][id$=".${id}.arg.${field}.input"]`).first();
        await input.waitFor({ state: "visible", timeout: 30_000 }); await input.fill(value);
      }
      const execute = page.locator(`[id^="command-"][id$=".${id}-execute"]`).first();
      assert(await waitFor(30_000, () => execute.isEnabled()), `${id} did not accept its arguments`); await execute.click();
    };
    const save = async (name: string, restored: boolean) => {
      const path = join(localeOut, `${name}.xlsx`);
      const saved = await s.download(async () => { await s.clickAction("saveArtifactFile"); }, path, 180_000);
      assert(saved.ok, `Save File failed: ${JSON.stringify(saved.notes)}`);
      const expected = join(localeOut, `${name}.expect.json`);
      const cells: Record<string, string> = { "Alpha!A1": "alpha kept" };
      if (restored) cells["Beta!A1"] = "beta restored";
      writeFileSync(expected, JSON.stringify({ sheetNames: fixture.orders[restored ? "undo" : "remove"], cells }));
      const oracle = spawnSync(python, ["-I", "-W", "ignore", join(here, "xlsx-window-model-oracle.py"), path, expected], { encoding: "utf8", timeout: 120_000 });
      assert.equal(oracle.status, 0, `openpyxl disagrees: ${oracle.stderr.slice(0, 800)} ${oracle.stdout.slice(0, 800)} ${oracle.error?.message ?? ""}`);
    };
    const labels = fixture.locales[locale];
    await step("add", async () => { await invoke("add-worksheet", labels.add, {name: fixture.add}); await waitOrder(fixture.orders.add); });
    await step("rename", async () => { await invoke("rename-worksheet", labels.rename, {name: fixture.add, value: fixture.rename}); await waitOrder(fixture.orders.rename); });
    await step("move", async () => { await invoke("move-worksheet", labels.move, {name: fixture.rename, position: String(fixture.movePosition)}); await waitOrder(fixture.orders.move); });
    await step("remove", async () => { await invoke("remove-worksheet", labels.remove, {name: fixture.remove}); await waitOrder(fixture.orders.remove); });
    await step("save-removed", () => save("removed", false));
    await step("undo-remove", async () => {
      const row = page.locator('[role="grid"]:visible [data-table-row-index="0"]').first(); await row.waitFor({ state: "visible", timeout: 30_000 });
      await row.focus(); await page.keyboard.press(`${process.platform === "darwin" ? "Meta" : "Control"}+z`); await waitOrder(fixture.orders.undo);
    });
    await step("save-restored", () => save("restored", true));
    assert.deepEqual(s.faults, [], "page or shell fault during journey"); await s.shot("worksheet-lifecycle-complete");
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

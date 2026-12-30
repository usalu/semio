/** 🔒 Receipt-pinned workbook structure protection browser journey. */
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { journeyLedger } from "./journey-ledger.mjs";
const cases = ["fixture", "add", "rename", "move", "remove", "export"] as const;
const args = process.argv.slice(2);
if (args.includes("--list")) { assert.equal(args.length, 1, "--list cannot be combined with a journey run"); console.log(cases.join("\n")); process.exit(0); }
assert(args.every(arg => arg === "en" || arg === "de" || arg.startsWith("--url=") || arg.startsWith("--receipt-sha256=")), "unknown argument");
const url = args.find(arg => arg.startsWith("--url="))?.slice(6) ?? "http://127.0.0.1:6290/";
const receipt = args.find(arg => arg.startsWith("--receipt-sha256="))?.slice("--receipt-sha256=".length) ?? "";
assert(/^[a-f0-9]{64}$/u.test(receipt), "provide --receipt-sha256=<candidate site receipt SHA-256>");
const locales = args.filter((arg): arg is "en" | "de" => arg === "en" || arg === "de");
if (!locales.length) locales.push("en", "de");
assert.equal(new Set(locales).size, locales.length, "duplicate locale");
const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, "🗑️generated", "structure-protection-journey"); mkdirSync(out, {recursive: true});
const ledger = journeyLedger(join(out, "verdicts.json"), url, receipt, locales, [...cases, "receipt"]);
const verdicts = ledger.verdicts as {locale: string; step: string; status: "pass" | "fail" | "provisional"; detail?: string}[];
const fixture = JSON.parse(readFileSync(join(here, "worksheet-lifecycle-journey.json"), "utf8")) as {
  file: string; add: string; rename: string; remove: string; movePosition: number;
  orders: {initial: string[]}; locales: Record<"en" | "de", {menu: string; add: string; rename: string; move: string; remove: string; navigatorRename: string}>;
};
const { verifyServedReceipt } = await import("./xlsx-release-receipt.ts");
const { session, root } = await import("./xlsx-window-model-harness.ts");
const dialect = process.env.XLSX_DIALECT ?? "transitional";
assert(["base", "transitional", "*"].includes(dialect), "this fixture supports transitional or wildcard Base, not Strict");
const editorId = `s.stdio.xlsx@ecma-376/${dialect === "base" ? "*" : dialect}#editor`;
const python = process.env.XLSX_ORACLE_PYTHON ?? join(root, process.platform === "win32" ? ".venv/Scripts/python.exe" : ".venv/bin/python");
const code = "stdio.xlsx.workbook-structure-protected";
const message = {en: "The workbook structure is protected.", de: "Die Struktur der Arbeitsmappe ist geschützt."};
let failed = false;
const oracle = (mode: string, path: string) => {
  const result = spawnSync(python, ["-I", "-W", "ignore", join(here, "structure-protection-fixture.py"), mode, path], {encoding: "utf8", timeout: 120_000});
  assert.equal(result.status, 0, `independent ${mode} failed: ${result.stderr.slice(0, 1000)} ${result.error?.message ?? ""}`);
};
await verifyServedReceipt(url, receipt);
for (const locale of locales) {
  const dir = join(out, locale); mkdirSync(dir, {recursive: true});
  const s = await session(locale, url, dir); const {page, waitFor} = s;
  let current = "fixture";
  const step = async (name: typeof cases[number], action: () => Promise<void>) => { current = name; await action(); verdicts.push({locale, step: name, status: "pass"}); console.log(`[${locale}] PASS ${name}`); };
  try {
    const input = join(dir, "locked-input.xlsx");
    await step("fixture", async () => { oracle("create", input); oracle("check", input); });
    await s.boot(); assert(s.verdicts.every(v => v.status !== "fail"), "shell boot or locale failed");
    const opened = await s.openViaPicker(readFileSync(input), "LockedStructure.xlsx", 1, editorId);
    assert(opened.opened.length > 0, `locked workbook did not open: ${JSON.stringify(opened.notes)}`);
    const navigator = () => page.locator('[data-slot="window"]').filter({has: page.locator('[data-ui-node-key="xlsx-sheets"]')}).first();
    const order = () => navigator().getByRole("textbox", {name: fixture.locales[locale].navigatorRename, exact: true}).evaluateAll(boxes => boxes.map(box => (box as HTMLInputElement).value));
    const waitOrder = async () => assert(await waitFor(120_000, async () => JSON.stringify(await order().catch(() => [])) === JSON.stringify(fixture.orders.initial)), "original worksheet order not visible");
    await waitOrder();
    const invoke = async (id: string, label: string, values: Record<string, string>) => {
      await s.clearNotices();
      const menu = page.locator('[id="ui.menuBar.actions"]').first(); await menu.waitFor({state: "visible", timeout: 30_000});
      assert.equal((await menu.textContent())?.trim(), fixture.locales[locale].menu);
      if ((await menu.getAttribute("aria-expanded")) !== "true") await menu.click();
      const entry = page.locator(`[role="menuitem"][id$=".${id}"]`).first(); await entry.waitFor({state: "visible", timeout: 30_000});
      assert((await entry.textContent())?.includes(label), `missing localized ${id}`); await entry.click();
      for (const [field, value] of Object.entries(values)) {
        const input = page.locator(`input[id^="command."][id$=".${id}.arg.${field}.input"]`).first();
        await input.waitFor({state: "visible", timeout: 30_000}); await input.fill(value);
      }
      const execute = page.locator(`[id^="command-"][id$=".${id}-execute"]`).first();
      assert(await waitFor(30_000, () => execute.isEnabled()), `${id} arguments were not accepted`);
      const before = (await s.notices()).length; await execute.click();
      assert(await waitFor(60_000, async () => (await s.notices()).slice(before).some(text => text.startsWith(`${code}|`) && text.includes(message[locale]))), `${id} did not emit a fresh localized protection notice: ${JSON.stringify((await s.notices()).slice(before))}`);
      await waitOrder();
    };
    const l = fixture.locales[locale];
    await step("add", () => invoke("add-worksheet", l.add, {name: fixture.add}));
    await step("rename", () => invoke("rename-worksheet", l.rename, {name: "Alpha", value: fixture.rename}));
    await step("move", () => invoke("move-worksheet", l.move, {name: "Beta", position: String(fixture.movePosition)}));
    await step("remove", () => invoke("remove-worksheet", l.remove, {name: fixture.remove}));
    await step("export", async () => {
      const path = join(dir, "locked-export.xlsx");
      const result = await s.download(async () => { await s.clickAction("saveArtifactFile"); }, path, 180_000);
      assert(result.ok, `Save File failed: ${JSON.stringify(result.notes)}`); oracle("check", path);
    });
    assert((await page.evaluate(() => document.documentElement.lang)).startsWith(locale), "locale changed during journey");
    assert(await page.locator(`[id="playground.navbar.roles.editor"][data-app-id=${JSON.stringify(editorId)}][aria-pressed="true"]`).isVisible(), "active app changed during journey");
    assert.deepEqual(s.faults, [], "page or shell fault during journey"); await s.shot("structure-protection-complete");
  } catch (error) {
    failed = true; verdicts.push({locale, step: current, status: "fail", detail: String(error).slice(0, 1200)});
    await s.shot(`failed-${current}`); console.error(`[${locale}] FAIL ${current}: ${String(error)}`);
  } finally {
    await s.browser.close();
    try { await verifyServedReceipt(url, receipt); verdicts.push({locale, step: "receipt", status: "pass"}); } catch (error) { failed = true; verdicts.push({locale, step: "receipt", status: "fail", detail: String(error).slice(0, 1200)}); }
    ledger.checkpoint();
  }
}
if (!ledger.finish()) failed = true;
if (failed) process.exitCode = 1;

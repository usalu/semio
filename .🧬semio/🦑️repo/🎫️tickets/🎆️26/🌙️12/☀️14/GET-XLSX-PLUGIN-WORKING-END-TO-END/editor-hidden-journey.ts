/** 🧭 Receipt-pinned hidden-axis editor selection and Go To journey. */
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { journeyLedger } from "./journey-ledger.mjs";
import { freshHiddenNotice } from "./editor-hidden-notice.mjs";
const cases = ["fixture", "visible-selection", "goto-visible", "goto-offscreen", "goto-hidden-refusal"] as const;
const args = process.argv.slice(2);
if (args.includes("--list")) { assert.equal(args.length, 1, "--list cannot be combined with a journey run"); console.log(cases.join("\n")); process.exit(0); }
assert(args.every(arg => arg === "en" || arg === "de" || arg.startsWith("--url=") || arg.startsWith("--receipt-sha256=")), "unknown argument");
const url = args.find(arg => arg.startsWith("--url="))?.slice(6) ?? "http://127.0.0.1:6290/";
const receipt = args.find(arg => arg.startsWith("--receipt-sha256="))?.slice("--receipt-sha256=".length) ?? "";
assert(/^[a-f0-9]{64}$/u.test(receipt), "provide --receipt-sha256=<candidate site receipt SHA-256>");
const locales = args.filter((arg): arg is "en" | "de" => arg === "en" || arg === "de"); if (!locales.length) locales.push("en", "de");
assert.equal(new Set(locales).size, locales.length, "duplicate locale");
const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, "🗑️generated", "editor-hidden-journey"); mkdirSync(out, {recursive: true});
const ledger = journeyLedger(join(out, "verdicts.json"), url, receipt, locales, [...cases, "receipt"]);
const verdicts = ledger.verdicts as {locale: string; step: string; status: "pass" | "fail" | "provisional"; detail?: string}[];
const fixture = JSON.parse(readFileSync(join(here, "editor-hidden-fixture.json"), "utf8")) as {file: string; sheet: string; cells: Record<string, string>; offscreen: string; hiddenTarget: string; locales: Record<"en" | "de", {goTo: string; hidden: string}>};
const { verifyServedReceipt } = await import("./xlsx-release-receipt.ts");
const { session, root, matrix } = await import("./xlsx-window-model-harness.ts");
const dialect = process.env.XLSX_DIALECT ?? "transitional";
assert(["base", "transitional", "*"].includes(dialect), "this fixture supports transitional or wildcard Base, not Strict");
const editorId = `s.stdio.xlsx@ecma-376/${dialect === "base" ? "*" : dialect}#editor`;
const python = process.env.XLSX_ORACLE_PYTHON ?? join(root, process.platform === "win32" ? ".venv/Scripts/python.exe" : ".venv/bin/python");
let failed = false;
const oracle = (mode: string, path: string) => {
  const result = spawnSync(python, ["-I", "-W", "ignore", join(here, "editor-hidden-oracle.py"), mode, path], {encoding: "utf8", timeout: 120_000});
  assert.equal(result.status, 0, `independent ${mode} oracle: ${result.stderr.slice(0, 1000)} ${result.error?.message ?? ""}`);
};
await verifyServedReceipt(url, receipt);
for (const locale of locales) {
  const dir = join(out, locale); mkdirSync(dir, {recursive: true});
  const s = await session(locale, url, dir); const {page, waitFor} = s;
  let current = "fixture";
  const step = async (name: typeof cases[number], action: () => Promise<void>) => { current = name; await action(); verdicts.push({locale, step: name, status: "pass"}); console.log(`[${locale}] PASS ${name}`); };
  try {
    const source = join(dir, "input.xlsx"); await step("fixture", async () => { oracle("create", source); oracle("check", source); });
    await s.boot(); assert(s.verdicts.every(v => v.status !== "fail"), "shell boot or locale failed");
    const opened = await s.openViaPicker(readFileSync(source), fixture.file, 1, editorId);
    assert(opened.opened.length > 0, `editor failed to open: ${JSON.stringify(opened.notes)}`);
    const grid = page.getByRole("grid", {name: fixture.sheet, exact: true}).first(); await grid.waitFor({state: "visible", timeout: 120_000});
    const owner = grid.locator('xpath=ancestor::*[@data-slot="window"][1]');
    const cell = (address: string) => grid.locator(`[data-table-cell-id$="!${address}"]`).first();
    const selected = async (address: string) => !!(await waitFor(60_000, async () => (await cell(address).isVisible().catch(() => false)) && (await cell(address).getAttribute("aria-selected").catch(() => null)) === "true"));
    const compact = async (address: string, row: number, column: number) => {
      const target = cell(address);
      assert.equal(await target.getAttribute("data-table-column-index"), String(column), `${address} compact column`);
      const rowNode = target.locator('xpath=ancestor::*[@data-table-row-index][1]');
      assert.equal(await rowNode.getAttribute("data-table-row-index"), String(row), `${address} compact row`);
      const physicalRow = address.replace(/^[A-Z]+/u, "");
      assert.equal((await rowNode.getByRole("rowheader").textContent())?.trim(), physicalRow, `${address} physical row heading`);
      assert.equal(await target.locator("input").first().getAttribute("aria-label"), address, `${address} accessible cell label`);
    };
    await step("visible-selection", async () => {
      await cell("A1").waitFor({state: "visible", timeout: 60_000}); await cell("C3").waitFor({state: "visible", timeout: 60_000}); await compact("A1", 0, 0); await compact("C3", 1, 1);
      await cell("A1").click(); assert(await selected("A1"), "A1 was not selected");
      await cell("C3").click(); assert(await selected("C3"), "C3 was not selected");
      assert.equal(await cell("B2").count(), 0, "hidden B2 materialized");
    });
    const gotoInput = async () => {
      const button = page.locator('[id="tool.goToCell"]').first();
      if (!(await button.isVisible().catch(() => false))) await matrix.clickUncovered(page, '[id="framework.category.tool"]');
      await button.waitFor({state: "visible", timeout: 30_000});
      if ((await button.getAttribute("aria-pressed")) !== "true" && (await button.getAttribute("aria-selected")) !== "true" && (await button.getAttribute("data-state")) !== "on") await button.click();
      const input = owner.locator('input[id^="xlsx-go-to/"]').first();
      if (!(await input.isVisible().catch(() => false))) { const toggle = owner.locator('[id$=".search.toggle"]').first(); if (await toggle.isVisible().catch(() => false)) await toggle.click(); }
      await input.waitFor({state: "visible", timeout: 30_000}); assert.equal(await input.getAttribute("placeholder"), fixture.locales[locale].goTo);
      return input;
    };
    const goto = async (address: string) => { const input = await gotoInput(); await input.fill(address); await input.press("Enter"); };
    await step("goto-visible", async () => { await cell("A1").click(); assert(await selected("A1")); await goto("C3"); assert(await selected("C3"), "Go To did not select physical C3"); await compact("C3", 1, 1); });
    await step("goto-offscreen", async () => {
      assert(!(await cell(fixture.offscreen).isVisible().catch(() => false)), "C40 should start offscreen");
      await goto(fixture.offscreen); assert(await selected(fixture.offscreen), "Go To did not reveal physical C40"); await compact("C40", 38, 1);
    });
    await step("goto-hidden-refusal", async () => {
      const input = await gotoInput(); await input.fill(fixture.hiddenTarget);
      await s.clearNotices();
      assert(await waitFor(15_000, async () => (await page.locator('[data-semio-transient-notice]:visible').count()) === 0), "earlier notice did not clear");
      assert(await selected(fixture.offscreen), "previous selection changed before hidden Go To");
      const before = (await s.notices()).length;
      await input.press("Enter");
      assert(await waitFor(60_000, async () => {
        const visibleMessages = await page.locator('[data-semio-transient-notice][role="alert"]:visible').evaluateAll(nodes => nodes.map(node => [...node.childNodes].filter(child => child.nodeType === Node.TEXT_NODE).map(child => child.textContent ?? "").join("").trim()));
        return freshHiddenNotice(await s.notices(), before, visibleMessages, fixture.locales[locale].hidden);
      }), `hidden Go To did not emit the fresh localized notice: ${JSON.stringify((await s.notices()).slice(before))}`);
      assert(await selected(fixture.offscreen), "hidden target changed the visible selection");
      assert.equal(await cell(fixture.hiddenTarget).count(), 0, "hidden target was revealed");
      const exported = join(dir, "after-hidden-goto.xlsx");
      const result = await s.download(async () => { await s.clickAction("saveArtifactFile"); }, exported, 180_000);
      assert(result.ok, `Save File failed: ${JSON.stringify(result.notes)}`); oracle("check", exported);
      assert(await selected(fixture.offscreen), "selection changed after export");
    });
    assert((await page.evaluate(() => document.documentElement.lang)).startsWith(locale), "locale changed during journey");
    assert(await page.locator(`[id="playground.navbar.roles.editor"][data-app-id=${JSON.stringify(editorId)}][aria-pressed="true"]`).isVisible(), "active app changed during journey");
    assert.deepEqual(s.faults, [], "page or shell fault during journey"); await s.shot("editor-hidden-complete");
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

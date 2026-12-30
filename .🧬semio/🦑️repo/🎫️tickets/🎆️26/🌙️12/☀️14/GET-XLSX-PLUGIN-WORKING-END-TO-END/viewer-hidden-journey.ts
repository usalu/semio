/** 👁 Receipt-pinned viewer hidden-row and hidden-column smoke journey. */
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { journeyLedger } from "./journey-ledger.mjs";
const cases = ["fixture", "viewer-import", "visible-addresses", "hidden-exclusion", "frozen-split"] as const;
const args = process.argv.slice(2);
if (args.includes("--list")) { assert.equal(args.length, 1, "--list cannot be combined with a journey run"); console.log(cases.join("\n")); process.exit(0); }
assert(args.every(arg => arg === "en" || arg === "de" || arg.startsWith("--url=") || arg.startsWith("--receipt-sha256=")), "unknown argument");
const url = args.find(arg => arg.startsWith("--url="))?.slice(6) ?? "http://127.0.0.1:6290/";
const receipt = args.find(arg => arg.startsWith("--receipt-sha256="))?.slice("--receipt-sha256=".length) ?? "";
assert(/^[a-f0-9]{64}$/u.test(receipt), "provide --receipt-sha256=<candidate site receipt SHA-256>");
const locales = args.filter((arg): arg is "en" | "de" => arg === "en" || arg === "de"); if (!locales.length) locales.push("en", "de");
assert.equal(new Set(locales).size, locales.length, "duplicate locale");
const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, "🗑️generated", "viewer-hidden-journey"); mkdirSync(out, {recursive: true});
const ledger = journeyLedger(join(out, "verdicts.json"), url, receipt, locales, [...cases, "receipt"]);
const verdicts = ledger.verdicts as {locale: string; step: string; status: "pass" | "fail" | "provisional"; detail?: string}[];
const fixture = JSON.parse(readFileSync(join(here, "viewer-hidden-fixture.json"), "utf8")) as {file: string; sheet: string; cells: Record<string, string>};
const { verifyServedReceipt } = await import("./xlsx-release-receipt.ts");
const { session, root } = await import("./xlsx-window-model-harness.ts");
const dialect = process.env.XLSX_DIALECT ?? "transitional";
assert(["base", "transitional", "*"].includes(dialect), "this fixture supports transitional or wildcard Base, not Strict");
const app = `s.stdio.xlsx@ecma-376/${dialect === "base" ? "*" : dialect}`;
const python = process.env.XLSX_ORACLE_PYTHON ?? join(root, process.platform === "win32" ? ".venv/Scripts/python.exe" : ".venv/bin/python");
let failed = false;
const oracle = (mode: string, path: string) => {
  const result = spawnSync(python, ["-I", "-W", "ignore", join(here, "viewer-hidden-oracle.py"), mode, path], {encoding: "utf8", timeout: 120_000});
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
    await step("viewer-import", async () => {
      const opened = await s.openViaPicker(readFileSync(source), fixture.file, 1, `${app}#editor`);
      assert(opened.opened.length > 0, `file did not open: ${JSON.stringify(opened.notes)}`);
      await page.locator('[id="playground.navbar.roles.viewer"]').click({timeout: 30_000});
      assert(await waitFor(60_000, () => page.locator(`[id="playground.navbar.roles.viewer"][data-app-id=${JSON.stringify(`${app}#viewer`)}]`).isVisible()), `selected app is not ${app}#viewer`);
    });
    const grid = page.getByRole("grid", {name: fixture.sheet, exact: true}).first(); await grid.waitFor({state: "visible", timeout: 120_000});
    const row = (index: number) => grid.locator(`[data-table-row-index="${index}"]`).first();
    const cell = (r: number, c: number) => row(r).locator(`[role="gridcell"][data-table-column-index="${c}"]`).first();
    const header = (index: number) => grid.locator(`[role="columnheader"][data-table-column-index="${index}"]`).first();
    const text = async (locator: ReturnType<typeof cell>) => (await locator.textContent().catch(() => ""))?.trim() ?? "";
    const cellValue = async (r: number, c: number) => cell(r, c).evaluate(element => {
      const value = element.querySelector("p[data-ui-node-key]");
      return value ? [...value.childNodes].filter(node => node.nodeType === Node.TEXT_NODE).map(node => node.textContent ?? "").join("").trim() : "";
    }).catch(() => "");
    const address = async (r: number, c: number, expected: string) => {
      const facts = await cell(r, c).evaluate(element => {
        const value = element.querySelector("p[data-ui-node-key]");
        const ids = (value?.getAttribute("aria-describedby") ?? "").split(/\s+/u).filter(Boolean);
        return ids.map(id => {
          const targets = [...document.querySelectorAll("[id]")].filter(node => node.id === id);
          const target = targets[0];
          return {count: targets.length, local: !!value && !!target && value.contains(target), hidden: !!target?.classList.contains("sr-only"), text: target?.textContent?.trim() ?? ""};
        });
      });
      assert(facts.some(item => item.count === 1 && item.local && item.hidden && item.text === expected), `missing unique local physical address description ${expected}: ${JSON.stringify(facts)}`);
    };
    await step("visible-addresses", async () => {
      assert(await waitFor(90_000, async () => await cellValue(0, 0) === fixture.cells.A1 && await cellValue(0, 1) === fixture.cells.C1 && await cellValue(1, 0) === fixture.cells.A3 && await cellValue(1, 1) === fixture.cells.C3), "visible cells did not map A1/C1/A3/C3 to compact coordinates");
      assert.equal(await text(header(0)), "A"); assert.equal(await text(header(1)), "C");
      await address(0, 0, "A1"); await address(0, 1, "C1"); await address(1, 0, "A3"); await address(1, 1, "C3");
      assert((await row(0).getAttribute("data-ui-node-key"))?.endsWith("-row-1"), "first visible row lost physical row 1");
      assert((await row(1).getAttribute("data-ui-node-key"))?.endsWith("-row-3"), "second visible row lost physical row 3");
      assert.equal(await grid.locator('input:not([readonly]), textarea:not([readonly]), [contenteditable="true"]').count(), 0, "viewer exposes editable cells");
    });
    await step("hidden-exclusion", async () => {
      const rendered = await grid.textContent() ?? ""; const visiblePage = await page.locator("body").innerText();
      for (const address of ["B1", "A2", "B2", "C2", "B3"]) assert(!rendered.includes(fixture.cells[address]) && !visiblePage.includes(fixture.cells[address]), `hidden ${address} is exposed in the viewer`);
      assert.equal(await grid.locator('[data-ui-node-key$="-row-2"]').count(), 0, "hidden physical row 2 is rendered");
      assert.equal((await row(0).getByRole("rowheader").textContent())?.trim(), "1");
      assert.equal((await row(1).getByRole("rowheader").textContent())?.trim(), "3");
      assert.equal(await row(0).getAttribute("aria-rowindex"), "2");
      assert.equal(await row(1).getAttribute("aria-rowindex"), "3");
      assert.equal(await header(0).getAttribute("aria-colindex"), "2");
      assert.equal(await header(1).getAttribute("aria-colindex"), "3");
      assert.equal(await grid.getByRole("columnheader", {name: "B", exact: true}).count(), 0, "hidden column B is rendered");
    });
    await step("frozen-split", async () => {
      assert.equal(await row(0).evaluate(element => getComputedStyle(element).position), "sticky", "physical row 1 is not frozen");
      assert.equal(await row(1).evaluate(element => getComputedStyle(element).position), "static", "physical row 3 should be outside the frozen band");
      assert.equal(await header(0).evaluate(element => getComputedStyle(element).position), "sticky", "physical column A is not frozen");
      assert.equal(await header(1).evaluate(element => getComputedStyle(element).position), "static", "physical column C should be outside the frozen band");
    });
    assert((await page.evaluate(() => document.documentElement.lang)).startsWith(locale), "locale changed during journey");
    assert(await page.locator(`[id="playground.navbar.roles.viewer"][data-app-id=${JSON.stringify(`${app}#viewer`)}][aria-pressed="true"]`).isVisible(), "active app changed during journey");
    assert.deepEqual(s.faults, [], "page or shell fault during journey"); await s.shot("viewer-hidden-complete");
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

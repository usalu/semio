/** 📚 Receipt-pinned Base, Strict and Transitional editor/viewer smoke matrix. */
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
const cases = ["input", "editor-import", "editor-order", "edit", "export", "viewer-order", "viewer-grid"] as const;
const args = process.argv.slice(2);
if (args.includes("--list")) { console.log(cases.join("\n")); process.exit(0); }
assert(args.every(arg => ["en", "de", "base", "strict", "transitional"].includes(arg) || arg.startsWith("--url=") || arg.startsWith("--receipt-sha256=")), "unknown argument");
const url = args.find(arg => arg.startsWith("--url="))?.slice(6) ?? "http://127.0.0.1:6290/";
const receipt = args.find(arg => arg.startsWith("--receipt-sha256="))?.slice("--receipt-sha256=".length) ?? "";
assert(/^[a-f0-9]{64}$/u.test(receipt), "provide --receipt-sha256=<candidate site receipt SHA-256>");
const locales = args.filter((arg): arg is "en" | "de" => arg === "en" || arg === "de"); if (!locales.length) locales.push("en", "de");
const profiles = args.filter((arg): arg is "base" | "strict" | "transitional" => ["base", "strict", "transitional"].includes(arg)); if (!profiles.length) profiles.push("base", "strict", "transitional");
const here = dirname(fileURLToPath(import.meta.url));
const { verifyServedReceipt } = await import("./xlsx-release-receipt.ts");
const { session, root } = await import("./xlsx-window-model-harness.ts");
const { profileFixture } = await import("./profile-smoke-fixture.ts");
const python = process.env.XLSX_ORACLE_PYTHON ?? join(root, process.platform === "win32" ? ".venv/Scripts/python.exe" : ".venv/bin/python");
const out = join(here, "🗑️generated", "profile-smoke-journey"); mkdirSync(out, {recursive: true});
const verdicts: {locale: string; profile: string; step: string; status: "pass" | "fail"; detail?: string}[] = [];
let failed = false;
const oracle = (path: string, strict: boolean, value: string) => {
  const result = spawnSync(python, ["-I", "-W", "ignore", join(here, "profile-smoke-oracle.py"), path, strict ? "strict" : "transitional", value], {encoding: "utf8", timeout: 120_000});
  assert.equal(result.status, 0, `independent workbook oracle: ${result.stderr.slice(0, 1000)} ${result.error?.message ?? ""}`);
};
await verifyServedReceipt(url, receipt);
for (const profile of profiles) for (const locale of locales) {
  const dir = join(out, profile, locale); mkdirSync(dir, {recursive: true});
  const s = await session(locale, url, dir); const {page, waitFor} = s;
  const strict = profile === "strict", names = strict ? ["Märkte", "Länder"] : ["Data", "Notes"];
  const app = `s.stdio.xlsx@ecma-376/${profile === "base" ? "*" : profile}`;
  let current = "input";
  const step = async (name: typeof cases[number], action: () => Promise<void>) => { current = name; await action(); verdicts.push({locale, profile, step: name, status: "pass"}); console.log(`[${profile}/${locale}] PASS ${name}`); };
  try {
    const source = join(dir, "input.xlsx"); const bytes = profileFixture(strict); writeFileSync(source, bytes);
    await step("input", async () => { oracle(source, strict, strict ? "10" : "1200.5"); });
    await s.boot(); assert(s.verdicts.every(v => v.status !== "fail"), "shell boot or locale failed");
    let opened: string[] = [];
    await step("editor-import", async () => {
      const result = await s.openViaPicker(readFileSync(source), "Profile.xlsx", 2, `${app}#editor`); opened = result.opened;
      assert(opened.length >= 2, `editor failed to open: ${JSON.stringify(result.notes)}`);
      assert(await waitFor(30_000, () => page.locator(`[id="playground.navbar.roles.editor"][data-app-id=${JSON.stringify(`${app}#editor`)}]`).isVisible()), `selected editor is not ${app}`);
    });
    const windows = () => page.locator(opened.map(id => `[data-slot="window"][id=${JSON.stringify(id)}]`).join(","));
    const rows = () => windows().locator('[data-ui-node-key="xlsx-sheets"]:visible').getByRole("treeitem");
    const row = (name: string) => rows().filter({has: page.getByText(name, {exact: true})}).first();
    const order = async () => {
      const positions = await Promise.all(names.map(async name => {
        const node = row(name); if (!(await node.isVisible().catch(() => false))) return -1;
        return node.evaluate(element => [...document.querySelectorAll('[role="treeitem"]')].indexOf(element));
      }));
      return positions.every((v, i) => v >= 0 && (i === 0 || v > positions[i - 1]));
    };
    await step("editor-order", async () => assert(await waitFor(60_000, order), "editor sheet names/order unavailable"));
    const grid = () => windows().getByRole("grid", {name: names[0], exact: true}).first();
    await step("edit", async () => {
      await grid().waitFor({state: "visible", timeout: 90_000});
      const cell = grid().locator('[data-table-cell-id$="!B2"]').first(); await cell.click({timeout: 30_000});
      const field = cell.locator("input:not([data-table-pending-editor])").first();
      assert(await waitFor(30_000, () => field.isVisible()), "B2 editor missing");
      await page.keyboard.type("777"); await page.keyboard.press("Enter");
      assert(await waitFor(60_000, async () => (await field.count()) === 0 && /^777(?:[.,]00)?$/u.test((await cell.evaluate(element => element.querySelector("input")?.value ?? element.textContent ?? "").catch(() => "")).trim())), "B2 edit not committed");
    });
    await step("export", async () => {
      const path = join(dir, "edited.xlsx"); const result = await s.download(async () => { await s.clickAction("saveArtifactFile"); }, path, 180_000);
      assert(result.ok, `Save File failed: ${JSON.stringify(result.notes)}`); oracle(path, strict, "777");
    });
    await step("viewer-order", async () => {
      await page.locator('[id="playground.navbar.roles.viewer"]').click({timeout: 30_000});
      assert(await waitFor(60_000, () => page.locator(`[id="playground.navbar.roles.viewer"][data-app-id=${JSON.stringify(`${app}#viewer`)}]`).isVisible()), `selected viewer is not ${app}`);
      assert(await waitFor(60_000, order), "viewer sheet names/order unavailable");
    });
    await step("viewer-grid", async () => {
      assert(await waitFor(60_000, () => grid().isVisible()), "viewer grid missing");
      assert.equal(await grid().locator('input:not([readonly]), textarea:not([readonly]), [contenteditable="true"]').count(), 0, "viewer exposes editable cells");
      const cell = grid().locator('[data-table-row-index="1"] [data-table-column-index="1"]').first();
      assert(await waitFor(60_000, async () => /^777(?:[.,]00)?$/u.test((await cell.textContent().catch(() => ""))?.trim() ?? "")), "viewer does not show the edited value");
      await row(names[1]).getByText(names[1], {exact: true}).click();
      assert(await waitFor(60_000, async () => (await row(names[1]).getAttribute("aria-selected")) === "true"), "viewer could not select second worksheet");
    });
    assert.deepEqual(s.faults, [], "page or shell fault during journey"); await s.shot("profile-smoke-complete");
  } catch (error) {
    failed = true; verdicts.push({locale, profile, step: current, status: "fail", detail: String(error).slice(0, 1200)});
    await s.shot(`failed-${current}`); console.error(`[${profile}/${locale}] FAIL ${current}: ${String(error)}`);
  } finally {
    await s.browser.close();
    try { await verifyServedReceipt(url, receipt); } catch (error) { failed = true; verdicts.push({locale, profile, step: "receipt", status: "fail", detail: String(error).slice(0, 1200)}); }
    writeFileSync(join(out, "verdicts.json"), `${JSON.stringify({url, receiptSha256: receipt, verdicts}, null, 2)}\n`);
  }
}
if (failed) process.exitCode = 1;

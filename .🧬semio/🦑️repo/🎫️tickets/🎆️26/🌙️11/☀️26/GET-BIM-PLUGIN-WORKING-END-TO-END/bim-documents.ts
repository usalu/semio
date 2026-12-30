/** 🗂️ Acceptance scenario `documents`: new, named, listed, reopened and switched documents, through the File menu, the shortcuts and the dialog "Documents on this device". The server needs a data folder.
 *
 * Usage: `repo tools exec --light bun -- <this file> --url <origin> --out <directory> [--steps a,b]`, or as the runner's scenario `documents`. */
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { openDocumentLabel, readLibraryRows, requireLibraryDocument } from "./bim-document-list.ts";
import { createDriver, launchEditorPage, type Driver } from "./bim-editor-driver.ts";
import { keepEvidence } from "./bim-evidence.ts";
import { ledger, parseScenarioOptions, type Options } from "./bim-model-from-scratch-plan.ts";
import { NEW_ENTRY } from "./bim-small-house.ts";
import { runSteps, type Step } from "./bim-steps.ts";

export const FIRST = "Hall", SECOND = "Shed";

export function documentSteps(driver: Driver): readonly Step[] {
  const { page, arm, click, counts, enter, expect, idle, press, settle, show, type, visible } = driver;
  const dialog = () => page.getByRole("dialog").filter({ hasText: /Documents on this device|Dokumente auf diesem Gerät/u }).first();
  const library = () => page.locator("[data-semio-document-library]").first();
  const row = (name: string) => dialog().getByRole("button", { name: new RegExp(`^${name}(?![\\p{L}\\p{N}]).*(Changed|Geändert)`, "su") }).first();
  const shown = (name: string): Promise<boolean> => page.evaluate(({ shows }: { shows: string }) => document.title.startsWith(shows) && [...document.querySelectorAll<HTMLElement>("button")].some((button) => [`Rename ${shows}`, `${shows} umbenennen`].includes(button.getAttribute("aria-label") ?? "")), { shows: name });
  const named = async (name: string, when: string) => expect(await shown(name), `${when}: the bar and the tab title do not show ${name}`);
  const walls = async (wanted: number, when: string) => { const found = (await counts()).wall ?? 0; expect(found === wanted, `${when}: ${found} walls, expected ${wanted}`); };
  const wall = async (line: readonly [string, string]) => { await arm("w"); await enter(line[0]); await enter(line[1]); await idle(); await settle(1200); };
  const file = async (name: RegExp) => { await click(page.locator('[id="ui.menuBar.file"]').first()); await settle(400); await click(page.getByRole("menuitem", { name }).first()); await settle(2500); };
  const recent = async () => { await idle(); await press("ControlOrMeta+o"); await library().locator("visible=true").or(dialog().locator("visible=true")).first().waitFor({ state: "visible", timeout: 10000 }); };
  const open = async (name: string) => {
    await recent();
    if (await visible(library())) {
      requireLibraryDocument(await library().evaluate(readLibraryRows), name, driver.language);
      await click(library().getByRole("button", { name: openDocumentLabel(name, driver.language), exact: true }));
      await library().waitFor({ state: "hidden", timeout: 15000 });
    } else { await click(row(name)); await dialog().waitFor({ state: "hidden", timeout: 15000 }); }
    await settle(3000); await show("plan");
  };
  const rename = async (name: string) => {
    await idle();
    await press("Shift+F2");
    const field = page.getByRole("textbox", { name: /^(New name|Neuer Name)$/u }).first();
    await field.waitFor({ state: "visible", timeout: 10000 });
    await click(field);
    await press("ControlOrMeta+a");
    await type(name);
    await press("Enter");
    await settle(1500);
    if (await visible(dialog())) { await press("Escape"); await settle(500); }
  };
  return [
    ["new", async () => {
      await driver.boot();
      await file(NEW_ENTRY);
      await walls(0, "a new document");
      await named("Untitled", "a new document");
      expect(await visible(page.getByRole("combobox").filter({ hasText: driver.word("noExample") }).first()), "the example list still names an example");
    }],
    ["rename", async () => { await rename(FIRST); await named(FIRST, "after renaming"); await wall(["0, 0", "5<0"]); await walls(1, FIRST); }],
    ["keys-in-a-field", async () => {
      await driver.properties();
      const field = driver.node("bim-properties.name.input");
      const input = (await visible(field)) ? field : page.locator('[data-ui-node-key^="bim-properties."] input').first();
      await click(input);
      await press("ControlOrMeta+a");
      await type("typed");
      for (const key of ["ControlOrMeta+s", "Shift+F2"]) {
        await page.evaluate(() => { const scope = globalThis as { __kept?: boolean }; addEventListener("keydown", (event) => { if (event.key.toLowerCase() === "s" || event.key === "F2") setTimeout(() => { scope.__kept = event.defaultPrevented; }); }, { capture: true, once: true }); return true; }, { kept: true });
        await press(key);
        await settle(700);
        if (key === "ControlOrMeta+s") expect((await page.evaluate(() => (globalThis as { __kept?: boolean }).__kept === true, { kept: true })) === true, "Ctrl/Cmd+S in a text field is left to the browser, which opens its own save dialog");
        if (await visible(dialog())) { await press("Escape"); await settle(400); }
      }
      expect((await input.inputValue()) === "typed", "a shortcut pressed in a text field lost what was typed there");
      await driver.undo(1);
    }],
    ["second", async () => { await file(NEW_ENTRY); await walls(0, "the second document"); await rename(SECOND); await wall(["0, 0", "5<0"]); await wall(["0, 0", "4<90"]); await walls(2, SECOND); }],
    ["recent", async () => {
      await recent();
      if (await visible(library())) {
        const listed = await library().evaluate(readLibraryRows);
        const hall = requireLibraryDocument(listed, FIRST, driver.language);
        const shed = requireLibraryDocument(listed, SECOND, driver.language);
        expect(listed.indexOf(hall) > listed.indexOf(shed), `the list is not newest first: ${listed.map((entry) => entry.name).join(", ")}`);
        expect(shed.current, `${SECOND} is open and not marked as the current document`);
      } else {
        const listed: string[] = await dialog().getByRole("button", { name: /Changed|Geändert/u }).allInnerTexts();
        const at = (name: string) => listed.findIndex((text) => text.startsWith(name));
        expect(at(SECOND) >= 0 && at(FIRST) > at(SECOND), `the list is not newest first: ${listed.map((text) => text.split("\n")[0]).join(", ")}`);
        expect((await row(SECOND).getAttribute("aria-current")) === "true", `${SECOND} is open and not marked as the current document`);
      }
      await press("Escape");
      await open(FIRST);
      await named(FIRST, "opened from the list");
      await walls(1, "opened from the list");
    }],
    ["reload", async () => {
      await driver.reload();
      for (const [name, count] of [[FIRST, 1], [SECOND, 2]] as const) { await open(name); await named(name, "after a reload"); await walls(count, `${name} after a reload`); }
    }],
    ["switch", async () => {
      let [hall, shed] = [1, 2];
      for (const angle of [90, 45]) {
        await open(FIRST);
        await named(FIRST, "switched");
        await walls(hall, `${FIRST} after switching`);
        await arm("w");
        await enter("0, 0");
        await enter(`3<${angle}`);
        hall += 1;
        await open(SECOND);
        await named(SECOND, "switched");
        await walls(shed, `${SECOND} after switching`);
      }
      await open(FIRST);
      await walls(hall, "edits made just before switching");
    }],
  ];
}

async function main(options: Options): Promise<number> {
  await mkdir(options.out, { recursive: true });
  const { browser, page, errors, heard } = await launchEditorPage();
  try {
    const driver = createDriver(page, options.url, options.out);
    const { results } = await runSteps(driver, () => documentSteps(driver), {}, options, errors, (step, findings) => keepEvidence(page, heard, options.out, step, findings));
    const summary = ledger(results);
    await writeFile(join(options.out, "documents.json"), `${JSON.stringify({ url: options.url, when: new Date().toISOString(), ...summary, steps: results }, null, 2)}\n`);
    console.log(`failed: ${summary.failed.join(", ") || "none"}; report: ${join(options.out, "documents.json")}`);
    return summary.failed.length === 0 ? 0 : 1;
  } finally { await browser.close(); }
}

if (import.meta.main) process.exit(await main(parseScenarioOptions(process.argv.slice(2), process.env)));
